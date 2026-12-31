use gcbot_core::error::AppResult;

use crate::pool::{db_err, Db};

struct Migration {
    version: i64,
    name: &'static str,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "0001_auth_settings",
        sql: include_str!("../../../migrations/0001_auth_settings.sql"),
    },
    Migration {
        version: 2,
        name: "0002_accounts",
        sql: include_str!("../../../migrations/0002_accounts.sql"),
    },
    Migration {
        version: 3,
        name: "0003_conversations",
        sql: include_str!("../../../migrations/0003_conversations.sql"),
    },
    Migration {
        version: 4,
        name: "0004_orders",
        sql: include_str!("../../../migrations/0004_orders.sql"),
    },
    Migration {
        version: 5,
        name: "0005_automation",
        sql: include_str!("../../../migrations/0005_automation.sql"),
    },
    Migration {
        version: 6,
        name: "0006_workflows",
        sql: include_str!("../../../migrations/0006_workflows.sql"),
    },
    Migration {
        version: 7,
        name: "0007_message_media",
        sql: include_str!("../../../migrations/0007_message_media.sql"),
    },
];

pub fn run_migrations(db: &Db) -> AppResult<()> {
    db.with_conn(|conn| {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                applied_at INTEGER NOT NULL
            );",
        )
        .map_err(db_err)?;

        let mut applied = Vec::new();
        {
            let mut stmt = conn
                .prepare("SELECT version FROM schema_migrations")
                .map_err(db_err)?;
            let rows = stmt
                .query_map([], |row| row.get::<_, i64>(0))
                .map_err(db_err)?;
            for r in rows {
                applied.push(r.map_err(db_err)?);
            }
        }

        for m in MIGRATIONS {
            if applied.contains(&m.version) {
                continue;
            }
            let tx = conn.transaction().map_err(db_err)?;
            tx.execute_batch(m.sql).map_err(db_err)?;
            tx.execute(
                "INSERT INTO schema_migrations(version, name, applied_at) VALUES (?1, ?2, ?3)",
                rusqlite::params![m.version, m.name, gcbot_core::ids::now_ms()],
            )
            .map_err(db_err)?;
            tx.commit().map_err(db_err)?;
            tracing::info!("applied migration {} ({})", m.version, m.name);
        }
        Ok(())
    })
}
