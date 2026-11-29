use linuxready_core::{ErrorCode, Id, PublicError, ResultEnvelope, ResultStatus, SCHEMA_VERSION};
use serde::Serialize;
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::sync::Once;
use tauri::Manager;

static LOGGING: Once = Once::new();
struct AppState {
    options: SqliteConnectOptions,
    database: tokio::sync::OnceCell<SqlitePool>,
}

#[derive(Serialize)]
struct AppMetadata {
    name: &'static str,
    version: &'static str,
}

#[tauri::command]
fn app_metadata() -> ResultEnvelope<AppMetadata> {
    ResultEnvelope {
        schema_version: SCHEMA_VERSION,
        request_id: Id("app-metadata".into()),
        status: ResultStatus::Complete,
        data: Some(AppMetadata {
            name: "LinuxReady Suite",
            version: env!("CARGO_PKG_VERSION"),
        }),
        errors: vec![],
    }
}

#[tauri::command]
async fn set_locale(
    locale: String,
    state: tauri::State<'_, AppState>,
) -> Result<ResultEnvelope<()>, PublicError> {
    if !matches!(locale.as_str(), "en" | "es") {
        return Err(PublicError::invalid_input("locale.invalid"));
    }
    let pool = state
        .database
        .get_or_try_init(|| async {
            let pool = SqlitePool::connect_with(state.options.clone()).await?;
            sqlx::migrate!("./migrations").run(&pool).await?;
            Ok::<_, sqlx::Error>(pool)
        })
        .await
        .map_err(|_| PublicError {
            code: ErrorCode::Storage,
            message_key: "storage.initialization_failed".into(),
            retryable: true,
            capability: None,
        })?;
    if sqlx::query("INSERT INTO app_metadata (key, value) VALUES ('locale', ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')")
        .bind(locale)
        .execute(pool)
        .await
        .is_err() {
        tracing::error!(error_code = "storage_write_failed", "Local preference write failed");
        return Err(PublicError {
            code: ErrorCode::Storage,
            message_key: "storage.write_failed".into(),
            retryable: true,
            capability: None,
        });
    }
    Ok(ResultEnvelope {
        schema_version: SCHEMA_VERSION,
        request_id: Id("set-locale".into()),
        status: ResultStatus::Complete,
        data: Some(()),
        errors: vec![],
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    LOGGING.call_once(|| {
        let filter = tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
        let _ = tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_target(false)
            .try_init();
    });
    let builder = tauri::Builder::default();
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
    }));
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_window_state::Builder::default().build());

    builder
        .setup(|app| {
            let path = app.path().app_data_dir()?;
            std::fs::create_dir_all(&path)?;
            let database = path.join("linuxready.sqlite3");
            let options = SqliteConnectOptions::new()
                .filename(&database)
                .create_if_missing(true)
                .foreign_keys(true)
                .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal);
            app.manage(AppState {
                options,
                database: tokio::sync::OnceCell::new(),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![app_metadata, set_locale])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use sqlx::SqlitePool;

    #[tokio::test]
    async fn initial_migration_creates_local_metadata_store() {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        let table: String = sqlx::query_scalar(
            "SELECT name FROM sqlite_master WHERE type='table' AND name='app_metadata'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(table, "app_metadata");
        pool.close().await;
    }
}
