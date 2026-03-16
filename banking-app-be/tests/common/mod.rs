use axum::{
    body::Body,
    http::{header, Request, StatusCode},
    Router,
};
use diesel::prelude::*;
use diesel::r2d2::{self, ConnectionManager};
use http_body_util::BodyExt;
use once_cell::sync::Lazy;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

// Global test database pool (initialized once)
static TEST_DB_POOL: Lazy<DbPool> = Lazy::new(|| {
    let database_url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://banking_user:banking_password@localhost:5432/banking_test_db".to_string());

    let manager = ConnectionManager::<PgConnection>::new(database_url);
    r2d2::Pool::builder()
        .max_size(10)
        .build(manager)
        .expect("Failed to create test database pool")
});

// Counter for generating unique test data
static TEST_COUNTER: Lazy<Arc<Mutex<u32>>> = Lazy::new(|| Arc::new(Mutex::new(0)));

pub fn get_test_pool() -> DbPool {
    TEST_DB_POOL.clone()
}

/// Generate unique test email
pub fn unique_email() -> String {
    let mut counter = TEST_COUNTER.lock().unwrap();
    *counter += 1;
    format!("test_user_{}@example.com", counter)
}

/// Generate unique test username
pub fn unique_username() -> String {
    let mut counter = TEST_COUNTER.lock().unwrap();
    *counter += 1;
    format!("test_user_{}", counter)
}

/// Helper to make authenticated requests
pub struct TestClient {
    pub access_token: Option<String>,
}

impl TestClient {
    pub fn new() -> Self {
        Self {
            access_token: None,
        }
    }

    pub fn with_token(token: String) -> Self {
        Self {
            access_token: Some(token),
        }
    }

    /// Make a GET request
    pub async fn get(
        &self,
        app: &Router,
        uri: &str,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .uri(uri)
            .method("GET");

        if let Some(token) = &self.access_token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {}", token));
        }

        let request = request.body(Body::empty()).unwrap();
        self.send_request(app, request).await
    }

    /// Make a POST request
    pub async fn post<T: serde::Serialize>(
        &self,
        app: &Router,
        uri: &str,
        body: &T,
    ) -> (StatusCode, Value) {
        let body_json = serde_json::to_string(body).unwrap();
        let mut request = Request::builder()
            .uri(uri)
            .method("POST")
            .header(header::CONTENT_TYPE, "application/json");

        if let Some(token) = &self.access_token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {}", token));
        }

        let request = request.body(Body::from(body_json)).unwrap();
        self.send_request(app, request).await
    }

    /// Make a PUT request
    pub async fn put<T: serde::Serialize>(
        &self,
        app: &Router,
        uri: &str,
        body: &T,
    ) -> (StatusCode, Value) {
        let body_json = serde_json::to_string(body).unwrap();
        let mut request = Request::builder()
            .uri(uri)
            .method("PUT")
            .header(header::CONTENT_TYPE, "application/json");

        if let Some(token) = &self.access_token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {}", token));
        }

        let request = request.body(Body::from(body_json)).unwrap();
        self.send_request(app, request).await
    }

    /// Make a DELETE request
    pub async fn delete(
        &self,
        app: &Router,
        uri: &str,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .uri(uri)
            .method("DELETE");

        if let Some(token) = &self.access_token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {}", token));
        }

        let request = request.body(Body::empty()).unwrap();
        self.send_request(app, request).await
    }

    async fn send_request(
        &self,
        app: &Router,
        request: Request<Body>,
    ) -> (StatusCode, Value) {
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("Failed to send request");

        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let body_str = String::from_utf8(body.to_vec()).unwrap_or_default();

        let json: Value = if body_str.is_empty() {
            serde_json::json!({})
        } else {
            serde_json::from_str(&body_str).unwrap_or(serde_json::json!({}))
        };

        (status, json)
    }
}

/// Helper to parse JSON response
pub fn parse_response<T: DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).expect("Failed to parse response")
}

/// Clean up test data from database
pub fn cleanup_database(pool: &DbPool) {
    use diesel::sql_query;

    let mut conn = pool.get().expect("Failed to get connection");

    // Truncate all tables (in correct order due to foreign keys)
    let _ = sql_query("TRUNCATE TABLE refresh_tokens CASCADE").execute(&mut conn);
    let _ = sql_query("TRUNCATE TABLE transactions CASCADE").execute(&mut conn);
    let _ = sql_query("TRUNCATE TABLE accounts CASCADE").execute(&mut conn);
    let _ = sql_query("TRUNCATE TABLE passkeys CASCADE").execute(&mut conn);
    let _ = sql_query("TRUNCATE TABLE webauthn_challenges CASCADE").execute(&mut conn);
    let _ = sql_query("TRUNCATE TABLE audit_logs CASCADE").execute(&mut conn);
    let _ = sql_query("TRUNCATE TABLE users CASCADE").execute(&mut conn);
}

/// Create a test user directly in database
pub fn create_test_user(
    pool: &DbPool,
    email: &str,
    password: &str,
    role: &str,
) -> String {
    use diesel::insert_into;
    use diesel::RunQueryDsl;

    let mut conn = pool.get().expect("Failed to get connection");

    // Hash password
    let password_hash = bcrypt::hash(password, bcrypt::DEFAULT_COST).unwrap();

    // Insert user
    let user_id: String = diesel::sql_query(
        "INSERT INTO users (id, email, password_hash, full_name, role, created_at, updated_at)
         VALUES (gen_random_uuid(), $1, $2, $3, $4, NOW(), NOW())
         RETURNING id::text"
    )
    .bind::<diesel::sql_types::Text, _>(email)
    .bind::<diesel::sql_types::Text, _>(&password_hash)
    .bind::<diesel::sql_types::Text, _>("Test User")
    .bind::<diesel::sql_types::Text, _>(role)
    .get_result(&mut conn)
    .expect("Failed to create test user");

    user_id
}

/// Create test app router (simplified for testing)
pub async fn create_test_app() -> Router {
    // This will be implemented based on your actual app structure
    // For now, return a placeholder
    Router::new()
}
