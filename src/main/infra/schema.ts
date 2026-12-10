import type Database from 'better-sqlite3';

/**
 * Single source of truth for the catalog database layout.
 *
 * `user_version` 1 is the layout shipped through 0.5.x. Every table is created with
 * IF NOT EXISTS because earlier builds created tables lazily, so a version-1 file may
 * lack some of them. A future layout change appends a migration and raises
 * SCHEMA_VERSION; never edit a shipped statement in place.
 */
export const SCHEMA_VERSION = 1;

const TABLES = [
  // Legacy PoC table kept so older databases stay valid; no longer read or written.
  'CREATE TABLE IF NOT EXISTS poc_note(id INTEGER PRIMARY KEY CHECK(id=1),note TEXT NOT NULL,updated_at TEXT NOT NULL)',
  'CREATE TABLE IF NOT EXISTS projects(id TEXT PRIMARY KEY,name TEXT NOT NULL,root TEXT NOT NULL,root_key TEXT UNIQUE NOT NULL,engine TEXT NOT NULL,status TEXT NOT NULL,created TEXT NOT NULL)',
  'CREATE TABLE IF NOT EXISTS assets(id TEXT PRIMARY KEY,project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,path TEXT NOT NULL,hash TEXT,width INTEGER,height INTEGER,alpha INTEGER,error TEXT,UNIQUE(project_id,path))',
  'CREATE TABLE IF NOT EXISTS project_codecs(project_id TEXT PRIMARY KEY REFERENCES projects(id),encryption_key TEXT,system_hash TEXT NOT NULL)',
  'CREATE TABLE IF NOT EXISTS project_profiles(project_id TEXT PRIMARY KEY REFERENCES projects(id),cover TEXT)',
  'CREATE TABLE IF NOT EXISTS versions(id TEXT PRIMARY KEY,asset_id TEXT NOT NULL REFERENCES assets(id),number INTEGER NOT NULL,hash TEXT NOT NULL,width INTEGER NOT NULL,height INTEGER NOT NULL,alpha INTEGER NOT NULL,name TEXT NOT NULL,created TEXT NOT NULL,differences TEXT NOT NULL,UNIQUE(asset_id,number))',
  'CREATE TABLE IF NOT EXISTS version_deletions(id TEXT PRIMARY KEY,asset_id TEXT NOT NULL)',
  'CREATE TABLE IF NOT EXISTS selections(asset_id TEXT PRIMARY KEY REFERENCES assets(id),active TEXT,deployed TEXT,next_number INTEGER NOT NULL DEFAULT 1)',
  'CREATE TABLE IF NOT EXISTS operations(id TEXT PRIMARY KEY,project_id TEXT NOT NULL,kind TEXT NOT NULL,status TEXT NOT NULL,items TEXT NOT NULL,error TEXT)',
  'CREATE TABLE IF NOT EXISTS groups(id TEXT PRIMARY KEY,project_id TEXT NOT NULL REFERENCES projects(id),name TEXT NOT NULL,UNIQUE(project_id,name))',
  'CREATE TABLE IF NOT EXISTS group_members(group_id TEXT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,asset_id TEXT NOT NULL REFERENCES assets(id),PRIMARY KEY(group_id,asset_id))',
  // Legacy: written only by the removed ProjectDeletion service; kept for older databases.
  'CREATE TABLE IF NOT EXISTS deletion_jobs(project_id TEXT PRIMARY KEY,name TEXT NOT NULL,status TEXT NOT NULL,error TEXT)',
  'CREATE TABLE IF NOT EXISTS storage_probe(id INTEGER PRIMARY KEY,value TEXT)',
];

export function applySchema(db: Database.Database) {
  const version = db.pragma('user_version', { simple: true }) as number;
  if (version > SCHEMA_VERSION) throw new Error('資料庫版本較新，請使用相符版本的工具');
  db.transaction(() => {
    for (const sql of TABLES) db.exec(sql);
    if (version < SCHEMA_VERSION) db.pragma(`user_version = ${SCHEMA_VERSION}`);
  })();
}
