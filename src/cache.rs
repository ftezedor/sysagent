use rusqlite::{params, Connection, Result};
use std::sync::Mutex;

pub struct CommandRow {
    pub id: String,
    pub command: String,
    pub safe: bool,
}

pub struct Cache {
    conn: Mutex<Connection>,
}

impl Cache {
    pub fn new(db_path: &str) -> Result<Self> {
        if let Some(parent) = std::path::Path::new(db_path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let conn = Connection::open(db_path)?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS command_cache (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                natural_input TEXT NOT NULL UNIQUE,
                shell_command TEXT NOT NULL,
                unsafe boolean DEFAULT 1,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                hit_count INTEGER DEFAULT 0
            )",
            [],
        )?;

        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_natural_input ON command_cache(natural_input)",
            [],
        )?;

        Ok(Cache {
            conn: Mutex::new(conn),
        })
    }

    pub fn get(&self, natural_input: &str) -> Option<CommandRow> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, shell_command, unsafe FROM command_cache WHERE natural_input = ?")
            .ok()?;

        let mut rows = stmt.query(params![natural_input]).ok()?;

        if let Some(row) = rows.next().ok()? {
            // let command: String = row.get(0).ok()?;
            // let id: String = row.get(0).ok()?;

            let cmd_row = CommandRow {
                id: row.get(0).ok()?,
                command: row.get(1).ok()?,
                safe: row.get(2).ok()?,
            };

            let _ = conn.execute(
                "UPDATE command_cache SET hit_count = hit_count + 1 WHERE id = ?",
                params![cmd_row.id],
            );

            Some(cmd_row)
        } else {
            None
        }
    }

    pub fn insert(&self, natural_input: &str, shell_command: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO command_cache (natural_input, shell_command, unsafe) VALUES (?, ?, ?)",
            params![natural_input, shell_command],
        )?;
        Ok(())
    }

    pub fn upsert(&self, natural_input: &str, shell_command: &str, is_unsafe: bool) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "
        INSERT INTO command_cache (
            natural_input,
            shell_command,
            unsafe
        )
        VALUES (?, ?, ?)
        ON CONFLICT (natural_input)
        DO UPDATE SET
            shell_command = excluded.shell_command,
            unsafe = excluded.unsafe
        ",
            params![natural_input, shell_command, is_unsafe,],
        )?;

        Ok(())
    }
}
