// Database connection module

use diesel::pg::PgConnection;
use diesel::r2d2::{ConnectionManager, Pool, PooledConnection};
use diesel::connection::{Connection as DieselConnection, SimpleConnection};
use diesel::RunQueryDsl;
use std::env;
use std::fs;
use std::path::Path;

pub type DbPool = Pool<ConnectionManager<PgConnection>>;
pub type DbConnection = PooledConnection<ConnectionManager<PgConnection>>;

/// Run all pending migrations on the database
pub fn run_migrations(pool: &DbPool) -> Result<(), Box<dyn std::error::Error>> {
    println!("🔄 Running database migrations...");

    let mut conn = pool.get()?;

    // Create migrations tracking table if it doesn't exist
    diesel::sql_query(
        "CREATE TABLE IF NOT EXISTS __diesel_schema_migrations (
            version VARCHAR(50) PRIMARY KEY,
            run_on TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )"
    ).execute(&mut conn)?;

    // Get list of already run migrations
    let run_migrations: Vec<String> = diesel::sql_query(
        "SELECT version FROM __diesel_schema_migrations ORDER BY version"
    )
    .load::<MigrationVersion>(&mut conn)?
    .into_iter()
    .map(|m| m.version)
    .collect();

    // Read migration files from the migrations directory
    let migrations_dir = Path::new("migrations");
    if !migrations_dir.exists() {
        println!("⚠ Migrations directory not found, skipping migrations");
        return Ok(());
    }

    let mut migration_files: Vec<_> = fs::read_dir(migrations_dir)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry.path().extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext == "sql")
                .unwrap_or(false)
        })
        .collect();

    // Sort by filename to ensure correct order
    migration_files.sort_by_key(|entry| entry.file_name());

    let mut migrations_run = 0;

    for entry in migration_files {
        let file_name = entry.file_name().to_string_lossy().to_string();
        let migration_version = file_name.replace(".sql", "");

        // Skip if already run
        if run_migrations.contains(&migration_version) {
            continue;
        }

        println!("  → Running migration: {}", file_name);

        // Execute the migration SQL directly over the connection.
        // batch_execute handles multiple statements per file, and the
        // transaction ensures a failed migration leaves no partial changes.
        let sql = fs::read_to_string(entry.path())
            .map_err(|e| format!("Failed to read migration {}: {}", file_name, e))?;

        conn.transaction::<_, Box<dyn std::error::Error>, _>(|c| {
            c.batch_execute(&sql)?;
            diesel::sql_query(format!(
                "INSERT INTO __diesel_schema_migrations (version) VALUES ('{}')",
                migration_version.replace('\'', "''")
            ))
            .execute(c)?;
            Ok(())
        })
        .map_err(|e| format!("Migration {} failed: {}", file_name, e))?;

        migrations_run += 1;
    }

    if migrations_run > 0 {
        println!("✓ {} migration(s) completed successfully", migrations_run);
    } else {
        println!("✓ Database is up to date, no migrations needed");
    }

    Ok(())
}

#[derive(QueryableByName)]
struct MigrationVersion {
    #[diesel(sql_type = diesel::sql_types::Text)]
    version: String,
}

pub fn establish_connection_pool() -> DbPool {
    // Try to construct DATABASE_URL from components, or use provided DATABASE_URL, or use default
    let database_url = if let Ok(url) = env::var("DATABASE_URL") {
        println!("Using DATABASE_URL from environment");
        url
    } else {
        let user = env::var("POSTGRES_USER").unwrap_or_else(|_| "banking_user".to_string());
        let password = env::var("POSTGRES_PASSWORD").unwrap_or_else(|_| "banking_password".to_string());
        let host = env::var("POSTGRES_HOST").unwrap_or_else(|_| "postgres-service".to_string());
        let port = env::var("POSTGRES_PORT").unwrap_or_else(|_| "5432".to_string());
        let db = env::var("POSTGRES_DB").unwrap_or_else(|_| "banking_db".to_string());
        format!("postgres://{}:{}@{}:{}/{}", user, password, host, port, db)
    };

    println!("Connecting to database...");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    Pool::builder()
        .max_size(10)
        .connection_timeout(std::time::Duration::from_secs(5))
        .build(manager)
        .expect("Failed to create database pool")
}
