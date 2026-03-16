mod common;

use axum::http::StatusCode;
use serde_json::json;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn test_register_new_user() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    let email = common::unique_email();
    let register_data = json!({
        "email": email,
        "password": "SecurePass123!",
        "full_name": "Test User"
    });

    // Execute
    let (status, response) = client.post(&app, "/api/v1/auth/register", &register_data).await;

    // Verify
    assert_eq!(status, StatusCode::CREATED, "Registration should succeed");
    assert!(response["id"].as_str().is_some(), "Should return user ID");
    assert_eq!(response["email"].as_str().unwrap(), email);
    assert!(response["password_hash"].is_null(), "Should not expose password hash");

    // Verify user exists in database
    use diesel::prelude::*;
    let mut conn = pool.get().unwrap();
    let count: i64 = diesel::sql_query("SELECT COUNT(*) as count FROM users WHERE email = $1")
        .bind::<diesel::sql_types::Text, _>(&email)
        .get_result::<(i64,)>(&mut conn)
        .unwrap()
        .0;

    assert_eq!(count, 1, "User should be saved in database");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_register_duplicate_email() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    let email = common::unique_email();

    // Create first user
    common::create_test_user(&pool, &email, "password123", "user");

    // Try to register with same email
    let register_data = json!({
        "email": email,
        "password": "AnotherPass123!",
        "full_name": "Another User"
    });

    // Execute
    let (status, response) = client.post(&app, "/api/v1/auth/register", &register_data).await;

    // Verify
    assert_eq!(status, StatusCode::CONFLICT, "Should reject duplicate email");
    assert!(response["error"].as_str().unwrap().contains("already exists")
        || response["message"].as_str().unwrap().contains("already exists"));

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_register_invalid_email() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    let register_data = json!({
        "email": "not-an-email",
        "password": "SecurePass123!",
        "full_name": "Test User"
    });

    // Execute
    let (status, _response) = client.post(&app, "/api/v1/auth/register", &register_data).await;

    // Verify
    assert_eq!(status, StatusCode::BAD_REQUEST, "Should reject invalid email");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_register_weak_password() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    let register_data = json!({
        "email": common::unique_email(),
        "password": "123",  // Too short
        "full_name": "Test User"
    });

    // Execute
    let (status, _response) = client.post(&app, "/api/v1/auth/register", &register_data).await;

    // Verify
    assert_eq!(status, StatusCode::BAD_REQUEST, "Should reject weak password");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_login_success() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    let email = common::unique_email();
    let password = "SecurePass123!";

    // Create user
    common::create_test_user(&pool, &email, password, "user");

    // Login
    let login_data = json!({
        "email": email,
        "password": password
    });

    // Execute
    let (status, response) = client.post(&app, "/api/v1/auth/login", &login_data).await;

    // Verify
    assert_eq!(status, StatusCode::OK, "Login should succeed");
    assert!(response["access_token"].as_str().is_some(), "Should return access token");
    assert!(response["refresh_token"].as_str().is_some(), "Should return refresh token");
    assert_eq!(response["user"]["email"].as_str().unwrap(), email);

    // Verify tokens are valid JWTs (basic check)
    let access_token = response["access_token"].as_str().unwrap();
    assert!(access_token.split('.').count() == 3, "Access token should be valid JWT");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_login_wrong_password() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    let email = common::unique_email();

    // Create user
    common::create_test_user(&pool, &email, "CorrectPass123!", "user");

    // Login with wrong password
    let login_data = json!({
        "email": email,
        "password": "WrongPass123!"
    });

    // Execute
    let (status, _response) = client.post(&app, "/api/v1/auth/login", &login_data).await;

    // Verify
    assert_eq!(status, StatusCode::UNAUTHORIZED, "Should reject wrong password");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_login_nonexistent_user() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    let login_data = json!({
        "email": "nonexistent@example.com",
        "password": "SomePass123!"
    });

    // Execute
    let (status, _response) = client.post(&app, "/api/v1/auth/login", &login_data).await;

    // Verify
    assert_eq!(status, StatusCode::UNAUTHORIZED, "Should reject nonexistent user");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_logout_success() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    let email = common::unique_email();
    let password = "SecurePass123!";

    // Create user and login
    common::create_test_user(&pool, &email, password, "user");

    let login_data = json!({
        "email": email,
        "password": password
    });

    let (_, login_response) = client.post(&app, "/api/v1/auth/login", &login_data).await;
    let access_token = login_response["access_token"].as_str().unwrap().to_string();

    // Create authenticated client
    let auth_client = common::TestClient::with_token(access_token);

    // Execute logout
    let (status, _response) = auth_client.post(&app, "/api/v1/auth/logout", &json!({})).await;

    // Verify
    assert_eq!(status, StatusCode::OK, "Logout should succeed");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_refresh_token_success() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    let email = common::unique_email();
    let password = "SecurePass123!";

    // Create user and login
    common::create_test_user(&pool, &email, password, "user");

    let login_data = json!({
        "email": email,
        "password": password
    });

    let (_, login_response) = client.post(&app, "/api/v1/auth/login", &login_data).await;
    let refresh_token = login_response["refresh_token"].as_str().unwrap();

    // Execute refresh
    let refresh_data = json!({
        "refresh_token": refresh_token
    });

    let (status, response) = client.post(&app, "/api/v1/auth/refresh", &refresh_data).await;

    // Verify
    assert_eq!(status, StatusCode::OK, "Refresh should succeed");
    assert!(response["access_token"].as_str().is_some(), "Should return new access token");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_refresh_token_invalid() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    let refresh_data = json!({
        "refresh_token": "invalid_token_here"
    });

    // Execute
    let (status, _response) = client.post(&app, "/api/v1/auth/refresh", &refresh_data).await;

    // Verify
    assert_eq!(status, StatusCode::UNAUTHORIZED, "Should reject invalid refresh token");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_protected_route_without_token() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    // Execute - try to access protected route without token
    let (status, _response) = client.get(&app, "/api/v1/users").await;

    // Verify
    assert_eq!(status, StatusCode::UNAUTHORIZED, "Should reject request without token");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_protected_route_with_valid_token() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    let email = common::unique_email();
    let password = "SecurePass123!";

    // Create user and login
    common::create_test_user(&pool, &email, password, "user");

    let login_data = json!({
        "email": email,
        "password": password
    });

    let (_, login_response) = client.post(&app, "/api/v1/auth/login", &login_data).await;
    let access_token = login_response["access_token"].as_str().unwrap().to_string();

    // Create authenticated client
    let auth_client = common::TestClient::with_token(access_token);

    // Execute - access protected route with token
    let (status, _response) = auth_client.get(&app, "/api/v1/users").await;

    // Verify - should succeed or return appropriate status (not UNAUTHORIZED)
    assert_ne!(status, StatusCode::UNAUTHORIZED, "Should allow access with valid token");

    // Cleanup
    common::cleanup_database(&pool);
}
