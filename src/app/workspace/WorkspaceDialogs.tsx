import { t } from '../../i18n';
import { ImageViewer } from '../../shared/ui';
import { ApplySheet } from '../../features/apply/ApplySheet';
import { UploadDialog } from '../../features/import/UploadDialog';
import { ExportDialog } from '../../features/browse/ExportDialog';
import { GroupDialog } from '../../features/browse/GroupDialog';
import { RescanDialog } from '../../features/projects/RescanDialog';
import { AssetPicker, ProjectSettings } from '../../features/projects/ProjectDialogs';
import type { Workspace } from './useWorkspace';

/** The dialogs of the open project; each shows while its state in the workspace is set. */
export function WorkspaceDialogs({ workspace }: { workspace: Workspace }) {
  const { project, filter } = workspace;
  const currentGroup = filter.currentGroup;
  return (
    <>
      {workspace.large && (
        <ImageViewer preview={workspace.large} close={() => workspace.setLarge(null)} />
      )}
      {workspace.sheet && project && (
        <ApplySheet
          key={workspace.sheet.kind + workspace.sheet.ids.join()}
          project={project}
          assets={workspace.assets}
          states={workspace.states}
          kind={workspace.sheet.kind}
          preselected={workspace.sheet.ids}
          online={workspace.availability.online}
          onBusy={workspace.setChildBusy}
          close={workspace.closeSheet}
          done={workspace.applied}
        />
      )}
      {workspace.upload && (
        <UploadDialog
          asset={workspace.upload.asset}
          draft={workspace.upload.draft}
          close={() => workspace.setUpload(null)}
          done={workspace.uploaded}
          onBusy={workspace.setChildBusy}
        />
      )}
      {workspace.scanPlan && project && (
        <RescanDialog
          plan={workspace.scanPlan}
          busy={workspace.busy}
          progress={workspace.progress}
          confirm={workspace.commitScan}
          cancelScan={workspace.cancelScan}
          close={() => workspace.setScanPlan(null)}
        />
      )}
      {workspace.exporting && (
        <ExportDialog
          selectedCount={workspace.selected.length}
          initialScope={workspace.exporting}
          source={workspace.exportSource}
          setSource={workspace.setExportSource}
          busy={workspace.busy}
          exportImages={(scope) => void workspace.exportImages(scope)}
          close={() => workspace.setExporting(null)}
        />
      )}
      {workspace.groupDialog && (
        <GroupDialog
          action={workspace.groupDialog.action}
          groups={workspace.groups}
          currentName={currentGroup?.name}
          initialName={workspace.groupDialog.name}
          initialTarget={workspace.groupDialog.target}
          busy={workspace.busy}
          submit={(name, target) => void workspace.submitGroup(name, target)}
          close={() => workspace.setGroupDialog(null)}
        />
      )}
      {workspace.settings && project && (
        <ProjectSettings
          project={project}
          assets={workspace.assets}
          close={() => workspace.setSettings(false)}
          saved={workspace.projectSaved}
        />
      )}
      {workspace.addingAssets && currentGroup && (
        <AssetPicker
          title={t('新增素材至群組「{0}」', [currentGroup.name])}
          assets={workspace.assets}
          excluded={currentGroup.assetIds}
          close={() => workspace.setAddingAssets(false)}
          submit={workspace.addAssetsToGroup}
        />
      )}
    </>
  );
}
