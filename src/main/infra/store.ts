import Database from 'better-sqlite3';
import { applySchema } from './schema';
export class Store {
  readonly db: Database.Database;
  constructor(path: string) {
    this.db = new Database(path);
    try {
      this.db.pragma('journal_mode = WAL');
      this.db.pragma('synchronous = FULL');
      this.db.pragma('foreign_keys = ON');
      const s = this.settings();
      if (s.journal !== 'wal' || s.synchronous !== 2 || s.foreignKeys !== 1)
        throw new Error('SQLite 設定驗證失敗');
      applySchema(this.db);
    } catch (e) {
      this.db.close();
      throw e;
    }
  }
  settings() {
    return {
      journal: this.db.pragma('journal_mode', { simple: true }) as string,
      synchronous: this.db.pragma('synchronous', { simple: true }) as number,
      foreignKeys: this.db.pragma('foreign_keys', { simple: true }) as number,
    };
  }
  close() {
    this.db.close();
  }
}
