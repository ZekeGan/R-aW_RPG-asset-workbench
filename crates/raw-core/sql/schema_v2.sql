-- Catalog database layout, user_version 2 (0.7.14). Not applied on open: store::enable_trash runs it,
-- and raises user_version to 2, when a project is first moved to "Recently deleted".
-- A project in "Recently deleted": status 'trashed' in projects, its earlier status and
-- the deletion time (Unix milliseconds) here, so it can be restored or purged after 30 days.
CREATE TABLE IF NOT EXISTS project_trash(project_id TEXT PRIMARY KEY REFERENCES projects(id),deleted INTEGER NOT NULL,status TEXT NOT NULL);
