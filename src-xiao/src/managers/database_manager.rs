use sqlx::migrate::MigrateDatabase;

#[derive(Default, Debug)]
pub struct DbInstances(pub tokio::sync::Mutex<std::collections::HashMap<String, sqlx::Pool<sqlx::Sqlite>>>);

impl DbInstances {
    pub async fn setup_database(data_path: std::path::PathBuf) -> Self {
        let conn_url = data_path.join("ttl_storage.db");

        if !conn_url.exists() {
            std::fs::create_dir_all(&data_path).unwrap();
            if !sqlx::Sqlite::database_exists(conn_url.to_str().unwrap()).await.unwrap() {
                sqlx::Sqlite::create_database(conn_url.to_str().unwrap()).await.unwrap();
                log::info!("Initializing new database store...");
            }
        }

        let instances = Self::default();
        let mut tmp = instances.0.lock().await;
        let pool: sqlx::Pool<sqlx::Sqlite> = sqlx::Pool::connect(conn_url.to_str().unwrap()).await.unwrap();
        tmp.insert(String::from("db"), pool.clone());

        let migrator = sqlx::migrate::Migrator::new(MigrationList(super::db_migrations())).await.unwrap();
        migrator.run(&pool).await.unwrap();

        // Set app data paths properly
        let columns: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info('application_settings') WHERE upper(type) = 'TEXT'").fetch_all(&pool).await.unwrap();
        let set = columns.iter().map(|column| format!("\"{column}\" = REPLACE(\"{column}\", '%appdata%', $1)")).collect::<Vec<_>>().join(", ");
        sqlx::query(sqlx::AssertSqlSafe(format!("UPDATE application_settings SET {set}"))).bind(data_path.to_str().unwrap()).execute(&pool).await.unwrap();

        // Init default paths
        if let Some(row) = sqlx::query("SELECT * FROM application_settings WHERE id = 1").fetch_optional(&pool).await.unwrap() {
            let missing: Vec<String> = columns.iter().map(|column| std::path::PathBuf::from(sqlx::Row::get::<String, _>(&row, column.as_str()))).filter(|path| path.starts_with(&data_path) && !path.exists()).map(|path| format!("{}/", path.strip_prefix(&data_path).unwrap_or(&path).components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"))).collect();
            match fischl::utils::files::FileManager::new(&data_path, &missing, false, true, true) {
                Ok(files) => {
                    for dir in &missing {
                        if let Err(e) = files.create_dir(dir).await {
                            log::warn!("Failed to create {dir} in {}: {e}", data_path.display());
                        }
                    }
                }
                Err(e) => log::warn!("Failed to open {}: {e}", data_path.display()),
            }
        }
        drop(tmp);
        log::info!("Loaded database store...");
        instances
    }

    /// `SELECT * FROM table WHERE a = $1 AND ...`; Empty filter selects every row
    pub fn select(&self, table: &str, filter: &[(&str, DbValue)]) -> Vec<sqlx::sqlite::SqliteRow> {
        let sql = format!("SELECT * FROM \"{table}\"{}", Self::where_clause(filter, 1));
        crate::utils::run_async_command(async {
            let db = self.0.lock().await.get("db").unwrap().clone();
            Self::bind_values(sqlx::query(sqlx::AssertSqlSafe(sql)), filter).fetch_all(&db).await.unwrap()
        })
    }

    /// `INSERT INTO table (a, b) VALUES ($1, $2) RETURNING *`; The inserted row with its column defaults filled in
    pub fn insert(&self, table: &str, values: &[(&str, DbValue)]) -> Option<sqlx::sqlite::SqliteRow> {
        let columns = values.iter().map(|(column, _)| format!("\"{column}\"")).collect::<Vec<_>>().join(", ");
        let placeholders = (1..=values.len()).map(|index| format!("${index}")).collect::<Vec<_>>().join(", ");
        let sql = format!("INSERT INTO \"{table}\" ({columns}) VALUES ({placeholders}) RETURNING *");
        crate::utils::run_async_command(async {
            let db = self.0.lock().await.get("db").unwrap().clone();
            Self::bind_values(sqlx::query(sqlx::AssertSqlSafe(sql)), values).fetch_optional(&db).await.unwrap()
        })
    }

    /// `UPDATE table SET a = $1 WHERE b = $2`; true when a row changed. Empty filter updates every row
    pub fn update(&self, table: &str, values: &[(&str, DbValue)], filter: &[(&str, DbValue)]) -> bool {
        let set = values.iter().enumerate().map(|(index, (column, _))| format!("\"{column}\" = ${}", index + 1)).collect::<Vec<_>>().join(", ");
        self.execute(format!("UPDATE \"{table}\" SET {set}{}", Self::where_clause(filter, values.len() + 1)), &[values, filter].concat())
    }

    /// `DELETE FROM table WHERE a = $1`; true when a row was deleted. Empty filter deletes every row
    pub fn delete(&self, table: &str, filter: &[(&str, DbValue)]) -> bool { self.execute(format!("DELETE FROM \"{table}\"{}", Self::where_clause(filter, 1)), filter) }

    fn execute(&self, sql: String, values: &[(&str, DbValue)]) -> bool {
        crate::utils::run_async_command(async {
            let db = self.0.lock().await.get("db").unwrap().clone();
            Self::bind_values(sqlx::query(sqlx::AssertSqlSafe(sql)), values).execute(&db).await.unwrap()
        })
        .rows_affected()
            >= 1
    }

    fn where_clause(filter: &[(&str, DbValue)], first: usize) -> String {
        if filter.is_empty() {
            return String::new();
        }
        format!(" WHERE {}", filter.iter().enumerate().map(|(index, (column, _))| format!("\"{column}\" = ${}", first + index)).collect::<Vec<_>>().join(" AND "))
    }

    fn bind_values<'q>(query: sqlx::query::Query<'q, sqlx::Sqlite, sqlx::sqlite::SqliteArguments>, values: &[(&str, DbValue)]) -> sqlx::query::Query<'q, sqlx::Sqlite, sqlx::sqlite::SqliteArguments> {
        values.iter().fold(query, |query, (_, value)| match value.clone() {
            DbValue::Null => query.bind(None::<String>),
            DbValue::Bool(value) => query.bind(value),
            DbValue::Int(value) => query.bind(value),
            DbValue::Text(value) => query.bind(value),
        })
    }
}

#[derive(Debug)]
struct MigrationList(Vec<sqlx::migrate::Migration>);

impl sqlx::migrate::MigrationSource<'static> for MigrationList {
    fn resolve(self) -> std::pin::Pin<Box<dyn Future<Output = Result<Vec<sqlx::migrate::Migration>, sqlx::error::BoxDynError>> + Send>> { Box::pin(async move { Ok(self.0.into_iter().filter(|migration| migration.migration_type.is_up_migration()).collect()) }) }
}

#[derive(Debug, Clone)]
pub enum DbValue {
    Null,
    Bool(bool),
    Int(i64),
    Text(String),
}

impl From<bool> for DbValue {
    fn from(value: bool) -> Self { Self::Bool(value) }
}

impl From<i64> for DbValue {
    fn from(value: i64) -> Self { Self::Int(value) }
}

impl From<i32> for DbValue {
    fn from(value: i32) -> Self { Self::Int(value.into()) }
}

impl From<String> for DbValue {
    fn from(value: String) -> Self { Self::Text(value) }
}

impl From<&str> for DbValue {
    fn from(value: &str) -> Self { Self::Text(value.to_owned()) }
}

impl<T: Into<DbValue>> From<Option<T>> for DbValue {
    fn from(value: Option<T>) -> Self { value.map_or(Self::Null, Into::into) }
}
