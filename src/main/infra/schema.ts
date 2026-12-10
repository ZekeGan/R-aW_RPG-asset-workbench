import type Database from 'better-sqlite3';
// Shared with the Rust core (crates/raw-core/src/store.rs); edit the .sql file, not a copy.
import SCHEMA_V1 from '../../../crates/raw-core/sql/schema_v1.sql?raw';

/**
 * Catalog database layout. `user_version` 1 is the layout shipped through 0.5.x.
 * A future layout change adds a migration file and raises SCHEMA_VERSION here and in Rust.
 */
export const SCHEMA_VERSION = 1;

export function applySchema(db: Database.Database) {
  const version = db.pragma('user_version', { simple: true }) as number;
  if (version > SCHEMA_VERSION) throw new Error('資料庫版本較新，請使用相符版本的工具');
  db.transaction(() => {
    db.exec(SCHEMA_V1);
    if (version < SCHEMA_VERSION) db.pragma(`user_version = ${SCHEMA_VERSION}`);
  })();
}
