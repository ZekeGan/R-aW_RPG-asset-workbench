import { join } from 'node:path';
import { Store } from './infra/store';
import { Catalog } from './core/catalog';
import { Versions } from './core/versions';
import { Operations } from './core/operations';
import { Groups } from './core/groups';
import { Projects } from './core/projects';
import { BatchImports } from './core/batch';
import { Exporter } from './core/exporter';
import { WriteGuard } from './core/write-guard';

/**
 * Lazily constructed domain services sharing one database and data folder.
 * Nothing touches disk until a service is first used.
 */
export class Services {
  private _store?: Store;
  private _catalog?: Catalog;
  private _versions?: Versions;
  private _operations?: Operations;
  private _groups?: Groups;
  private _projects?: Projects;
  private _batch?: BatchImports;
  private _writeGuard?: WriteGuard;
  /** Set while a state-changing IPC request runs; one at a time. */
  taskBusy = false;

  constructor(
    readonly dataRoot: string,
    private consentLarge: (bytes: Buffer, name: string) => Promise<boolean>,
  ) {}

  get store() {
    return (this._store ??= new Store(join(this.dataRoot, 'catalog.sqlite')));
  }
  get catalog() {
    return (this._catalog ??= new Catalog(this.store, this.dataRoot));
  }
  get versions() {
    return (this._versions ??= new Versions(this.store, this.catalog, this.dataRoot));
  }
  get operations() {
    return (this._operations ??= new Operations(
      this.store,
      this.catalog,
      this.versions,
      this.dataRoot,
    ));
  }
  get groups() {
    return (this._groups ??= new Groups(this.store, this.catalog));
  }
  get projects() {
    return (this._projects ??= new Projects(
      this.store,
      this.catalog,
      this.versions,
      this.operations,
      this.dataRoot,
    ));
  }
  get batch() {
    return (this._batch ??= new BatchImports(this.catalog, this.versions, this.consentLarge));
  }
  get writeGuard() {
    return (this._writeGuard ??= new WriteGuard(this.dataRoot));
  }
  exporter() {
    return new Exporter(this.versions, this.catalog, this.dataRoot);
  }
  /** A scan can only be running if the catalog was ever constructed. */
  get scanning() {
    return this._catalog?.progress.running ?? false;
  }
  cancelScan() {
    this._catalog?.cancel();
  }
  /** Throws unless the asset's project accepts edits (no pending operation or deletion). */
  assertEditableAsset(assetId: string) {
    this.operations.assertEditable(this.versions.asset(assetId).projectId);
  }
  close() {
    this._store?.close();
  }
}
