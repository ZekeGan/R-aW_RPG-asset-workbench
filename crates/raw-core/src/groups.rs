//! Asset groups inside one project. Port of `src/main/core/groups.ts`.
//!
//! Groups are pure metadata: they never touch originals, versions or game files, and one
//! asset may belong to several groups.

use crate::catalog;
use crate::error::{Result, bail};
use crate::model::{Group, js_len, js_trim};
use crate::store::Store;
use std::collections::HashSet;

/// What [`Groups::change`] does with the given assets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupAction {
    Add,
    Remove,
    /// Delete the group itself (memberships go with it; assets are untouched).
    Delete,
}

/// Group service. `'a` says it borrows the store for as long as it lives: it cannot
/// outlive the database connection, and the compiler checks that for us.
pub struct Groups<'a> {
    store: &'a Store,
}

/// Validate and normalize a group name (1–80 characters after trimming, as JavaScript counts).
fn group_name(name: &str) -> Result<&str> {
    let name = js_trim(name);
    if name.is_empty() || js_len(name) > 80 {
        bail!("群組名稱需為 1–80 字");
    }
    Ok(name)
}

impl<'a> Groups<'a> {
    pub fn new(store: &'a Store) -> Self {
        Groups { store }
    }

    /// Groups of a project ordered by name, each with its member asset ids.
    pub fn list(&self, project_id: &str) -> Result<Vec<Group>> {
        let conn = &self.store.conn;
        catalog::assets(conn, project_id)?;
        let mut groups =
            conn.prepare("SELECT id,name FROM groups WHERE project_id=? ORDER BY name")?;
        let mut members = conn.prepare("SELECT asset_id FROM group_members WHERE group_id=?")?;
        let rows: Vec<(String, String)> = groups
            .query_map([project_id], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        rows.into_iter()
            .map(|(id, name)| {
                let asset_ids = members
                    .query_map([&id], |r| r.get(0))?
                    .collect::<rusqlite::Result<_>>()?;
                Ok(Group {
                    id,
                    project_id: project_id.to_string(),
                    name,
                    asset_ids,
                })
            })
            .collect()
    }

    pub fn create(&self, project_id: &str, name: &str) -> Result<Vec<Group>> {
        catalog::assets(&self.store.conn, project_id)?;
        let name = group_name(name)?;
        self.store.conn.execute(
            "INSERT INTO groups VALUES(?,?,?)",
            [&crate::new_id(), project_id, name],
        )?;
        self.list(project_id)
    }

    pub fn rename(&self, project_id: &str, id: &str, name: &str) -> Result<Vec<Group>> {
        let groups = self.list(project_id)?;
        if !groups.iter().any(|g| g.id == id) {
            bail!("群組不屬於此專案");
        }
        let name = group_name(name)?;
        if groups.iter().any(|g| g.id != id && g.name == name) {
            bail!("已有同名群組");
        }
        self.store.conn.execute(
            "UPDATE groups SET name=? WHERE id=? AND project_id=?",
            [name, id, project_id],
        )?;
        self.list(project_id)
    }

    /// Add or remove member assets, or delete the group. All-or-nothing.
    pub fn change(
        &self,
        project_id: &str,
        id: &str,
        action: GroupAction,
        asset_ids: &[String],
    ) -> Result<Vec<Group>> {
        if !self.list(project_id)?.iter().any(|g| g.id == id) {
            bail!("群組不屬於此專案");
        }
        let valid: HashSet<String> = catalog::assets(&self.store.conn, project_id)?
            .into_iter()
            .map(|a| a.id)
            .collect();
        if asset_ids.iter().any(|a| !valid.contains(a)) {
            bail!("素材不屬於此專案");
        }
        let tx = self.store.conn.unchecked_transaction()?;
        match action {
            GroupAction::Delete => {
                tx.execute("DELETE FROM groups WHERE id=?", [id])?;
            }
            GroupAction::Add | GroupAction::Remove => {
                let sql = if action == GroupAction::Add {
                    "INSERT OR IGNORE INTO group_members VALUES(?,?)"
                } else {
                    "DELETE FROM group_members WHERE group_id=? AND asset_id=?"
                };
                let mut stmt = tx.prepare(sql)?;
                for asset in asset_ids {
                    stmt.execute([id, asset.as_str()])?;
                }
            }
        }
        tx.commit()?;
        self.list(project_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Fixture, PNG, read};

    #[test]
    fn renames_only_the_owned_group_and_rejects_bad_names() {
        let f = Fixture::new();
        let g = Groups::new(&f.store);
        let group = g.create(&f.project, "A").unwrap().remove(0);
        g.create(&f.project, "B").unwrap();
        g.change(
            &f.project,
            &group.id,
            GroupAction::Add,
            &[f.assets[0].clone()],
        )
        .unwrap();
        for name in ["", "  ", &"x".repeat(81), "B"] {
            assert!(g.rename(&f.project, &group.id, name).is_err(), "{name:?}");
        }
        assert_eq!(
            g.rename(&f.project, "missing", "C")
                .unwrap_err()
                .to_string(),
            "群組不屬於此專案"
        );
        let (other, _, _) = f.add_project("other");
        assert_eq!(
            g.rename(&other, &group.id, "C").unwrap_err().to_string(),
            "群組不屬於此專案"
        );
        g.rename(&f.project, &group.id, "  新名稱  ").unwrap();
        g.rename(&f.project, &group.id, "新名稱").unwrap();
        let renamed = Groups::new(&f.store)
            .list(&f.project)
            .unwrap()
            .into_iter()
            .find(|x| x.id == group.id)
            .unwrap();
        assert_eq!(
            (renamed.name.as_str(), renamed.asset_ids),
            ("新名稱", vec![f.assets[0].clone()])
        );
        assert_eq!(read(&f.game.join("img/pictures/a.png")), PNG);
    }

    #[test]
    fn one_asset_in_many_groups_and_delete_keeps_assets() {
        let f = Fixture::new();
        let g = Groups::new(&f.store);
        let id = &f.assets[0];
        let a = g.create(&f.project, "A").unwrap().remove(0);
        let b = g
            .create(&f.project, "B")
            .unwrap()
            .into_iter()
            .find(|x| x.name == "B")
            .unwrap();
        // `from_ref` views one value as a one-element slice without cloning it.
        let one = std::slice::from_ref(id);
        g.change(&f.project, &a.id, GroupAction::Add, one).unwrap();
        g.change(&f.project, &b.id, GroupAction::Add, one).unwrap();
        g.change(&f.project, &a.id, GroupAction::Remove, one)
            .unwrap();
        let listed = g.list(&f.project).unwrap();
        assert_eq!(
            listed.iter().find(|x| x.id == b.id).unwrap().asset_ids,
            vec![id.clone()]
        );
        g.change(&f.project, &b.id, GroupAction::Delete, &[])
            .unwrap();
        assert_eq!(catalog::assets(&f.store.conn, &f.project).unwrap().len(), 2);
        assert_eq!(f.count("group_members"), 0);
    }

    #[test]
    fn rejects_cross_project_members_atomically() {
        let f = Fixture::new();
        let g = Groups::new(&f.store);
        let (_, other_assets, _) = f.add_project("other");
        let group = g.create(&f.project, "A").unwrap().remove(0);
        // A valid id next to a foreign one: nothing may be added.
        let mixed = [f.assets[0].clone(), other_assets[0].clone()];
        assert_eq!(
            g.change(&f.project, &group.id, GroupAction::Add, &mixed)
                .unwrap_err()
                .to_string(),
            "素材不屬於此專案"
        );
        assert_eq!(f.count("group_members"), 0);
        g.change(
            &f.project,
            &group.id,
            GroupAction::Add,
            &[f.assets[0].clone()],
        )
        .unwrap();
        assert_eq!(
            Groups::new(&f.store).list(&f.project).unwrap()[0].asset_ids,
            vec![f.assets[0].clone()]
        );
    }

    #[test]
    fn name_length_counts_like_javascript() {
        let f = Fixture::new();
        let g = Groups::new(&f.store);
        // 40 emoji are 80 UTF-16 units: allowed. 41 are 82: refused.
        assert!(g.create(&f.project, &"😀".repeat(40)).is_ok());
        assert!(g.create(&f.project, &"😀".repeat(41)).is_err());
    }
}
