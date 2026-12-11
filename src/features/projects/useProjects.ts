import { t } from '../../i18n';
import { api } from '../../shared/tauri-bridge';
import { useState } from 'react';
import type { Project, TrashedProject } from '../../shared/contracts';
import { value, type ToastState } from '../../shared/ui';

/** The project list and "Recently deleted". Actions report errors through `showError`. */
export function useProjects({
  showError,
  notify,
}: {
  showError: (e: unknown) => void;
  notify: (toast: ToastState) => void;
}) {
  const [projects, setProjects] = useState<Project[]>([]);
  const [trashed, setTrashed] = useState<TrashedProject[]>([]);
  /** When the lists were read; "days left" in Recently deleted counts from here. */
  const [checkedAt, setCheckedAt] = useState(() => Date.now());
  async function refresh() {
    const [p, tr] = await Promise.all([api.catalog.projects(), api.manager.trashed()]);
    setProjects(value(p));
    setTrashed(value(tr));
    setCheckedAt(Date.now());
  }
  /** Delete = move to "Recently deleted", undoable from the toast. */
  async function trash(p: Project) {
    try {
      value(await api.manager.trashProject(p.id));
      await refresh();
      notify({
        text: t('已將「{0}」移到最近刪除', [p.name]),
        undo: async () => {
          value(await api.manager.restoreProject(p.id));
          await refresh();
        },
      });
    } catch (e) {
      showError(e);
    }
  }
  async function restore(id: string) {
    try {
      value(await api.manager.restoreProject(id));
      await refresh();
    } catch (e) {
      showError(e);
    }
  }
  return { projects, trashed, checkedAt, refresh, trash, restore };
}
