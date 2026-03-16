mod common;

use axum::http::StatusCode;
use serde_json::json;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn test_create_account_success() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let email = common::unique_email();
    let user_id = common::create_test_user(&pool, &email, "password123", "user");

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    // Login to get token
    let login_data = json!({
        "email": email,
        "password": "password123"
    });

    let (_, login_response) = client.post(&app, "/api/v1/auth/login", &login_data).await;
    let access_token = login_response["access_token"].as_str().unwrap().to_string();
    let auth_client = common::TestClient::with_token(access_token);

    // Create account
    let account_data = json!({
        "account_type": "savings",
        "currency": "MYR"
    });

    // Execute
    let (status, response) = auth_client.post(&app, "/api/v1/accounts", &account_data).await;

    // Verify
    assert_eq!(status, StatusCode::CREATED, "Account creation should succeed");
    assert!(response["id"].as_str().is_some(), "Should return account ID");
    assert!(response["account_number"].as_str().is_some(), "Should generate account number");
    assert_eq!(response["account_type"].as_str().unwrap(), "savings");
    assert_eq!(response["currency"].as_str().unwrap(), "MYR");
    assert_eq!(response["balance"].as_str().unwrap(), "0.00");

    // Verify account saved in database
    use diesel::prelude::*;
    let mut conn = pool.get().unwrap();
    let count: i64 = diesel::sql_query(
        "SELECT COUNT(*) as count FROM accounts WHERE user_id::text = $1"
    )
    .bind::<diesel::sql_types::Text, _>(&user_id)
    .get_result::<(i64,)>(&mut conn)
    .unwrap()
    .0;

    assert_eq!(count, 1, "Account should be saved in database");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_create_account_invalid_type() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let email = common::unique_email();
    common::create_test_user(&pool, &email, "password123", "user");

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    // Login
    let login_data = json!({
        "email": email,
        "password": "password123"
    });

    let (_, login_response) = client.post(&app, "/api/v1/auth/login", &login_data).await;
    let access_token = login_response["access_token"].as_str().unwrap().to_string();
    let auth_client = common::TestClient::with_token(access_token);

    // Try to create account with invalid type
    let account_data = json!({
        "account_type": "invalid_type",
        "currency": "MYR"
    });

    // Execute
    let (status, _response) = auth_client.post(&app, "/api/v1/accounts", &account_data).await;

    // Verify
    assert_eq!(status, StatusCode::BAD_REQUEST, "Should reject invalid account type");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_get_user_accounts() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let email = common::unique_email();
    let user_id = common::create_test_user(&pool, &email, "password123", "user");

    // Create accounts directly in database
    use diesel::prelude::*;
    let mut conn = pool.get().unwrap();
    diesel::sql_query(
        "INSERT INTO accounts (id, user_id, account_number, account_type, currency, balance, created_at, updated_at)
         VALUES (gen_random_uuid(), $1::uuid, 'ACC001', 'savings', 'MYR', 1000.00, NOW(), NOW())"
    )
    .bind::<diesel::sql_types::Text, _>(&user_id)
    .execute(&mut conn)
    .unwrap();

    diesel::sql_query(
        "INSERT INTO accounts (id, user_id, account_number, account_type, currency, balance, created_at, updated_at)
         VALUES (gen_random_uuid(), $1::uuid, 'ACC002', 'checking', 'USD', 500.00, NOW(), NOW())"
    )
    .bind::<diesel::sql_types::Text, _>(&user_id)
    .execute(&mut conn)
    .unwrap();

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    // Login
    let login_data = json!({
        "email": email,
        "password": "password123"
    });

    let (_, login_response) = client.post(&app, "/api/v1/auth/login", &login_data).await;
    let access_token = login_response["access_token"].as_str().unwrap().to_string();
    let auth_client = common::TestClient::with_token(access_token);

    // Execute - Get accounts
    let (status, response) = auth_client.get(&app, "/api/v1/accounts").await;

    // Verify
    assert_eq!(status, StatusCode::OK, "Should return accounts");
    assert!(response.is_array(), "Should return array of accounts");
    assert_eq!(response.as_array().unwrap().len(), 2, "Should return both accounts");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_get_account_by_id() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let email = common::unique_email();
    let user_id = common::create_test_user(&pool, &email, "password123", "user");

    // Create account
    use diesel::prelude::*;
    let mut conn = pool.get().unwrap();
    let account_id: String = diesel::sql_query(
        "INSERT INTO accounts (id, user_id, account_number, account_type, currency, balance, created_at, updated_at)
         VALUES (gen_random_uuid(), $1::uuid, 'ACC001', 'savings', 'MYR', 1000.00, NOW(), NOW())
         RETURNING id::text"
    )
    .bind::<diesel::sql_types::Text, _>(&user_id)
    .get_result(&mut conn)
    .unwrap();

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    // Login
    let login_data = json!({
        "email": email,
        "password": "password123"
    });

    let (_, login_response) = client.post(&app, "/api/v1/auth/login", &login_data).await;
    let access_token = login_response["access_token"].as_str().unwrap().to_string();
    let auth_client = common::TestClient::with_token(access_token);

    // Execute
    let (status, response) = auth_client.get(&app, &format!("/api/v1/accounts/{}", account_id)).await;

    // Verify
    assert_eq!(status, StatusCode::OK, "Should return account");
    assert_eq!(response["id"].as_str().unwrap(), account_id);
    assert_eq!(response["account_number"].as_str().unwrap(), "ACC001");
    assert_eq!(response["balance"].as_str().unwrap(), "1000.00");

    // Cleanup
    common::cleanup_database(&pool);
}

#[tokio::test]
#[serial]
async fn test_cannot_access_other_user_account() {
    // Setup
    let pool = common::get_test_pool();
    common::cleanup_database(&pool);

    let email1 = common::unique_email();
    let user1_id = common::create_test_user(&pool, &email1, "password123", "user");

    let email2 = common::unique_email();
    let user2_id = common::create_test_user(&pool, &email2, "password123", "user");

    // Create account for user 2
    use diesel::prelude::*;
    let mut conn = pool.get().unwrap();
    let user2_account_id: String = diesel::sql_query(
        "INSERT INTO accounts (id, user_id, account_number, account_type, currency, balance, created_at, updated_at)
         VALUES (gen_random_uuid(), $1::uuid, 'ACC002', 'savings', 'MYR', 2000.00, NOW(), NOW())
         RETURNING id::text"
    )
    .bind::<diesel::sql_types::Text, _>(&user2_id)
    .get_result(&mut conn)
    .unwrap();

    let client = common::TestClient::new();
    let app = common::create_test_app().await;

    // Login as user 1
    let login_data = json!({
        "email": email1,
        "password": "password123"
    });

    let (_, login_response) = client.post(&app, "/api/v1/auth/login", &login_data).await;
    let access_token = login_response["access_token"].as_str().unwrap().to_string();
    let auth_client = common::TestClient::with_token(access_token);

    // Try to access user 2's account
    let (status, _response) = auth_client.get(&app, &format!("/api/v1/accounts/{}", user2_account_id)).await;

    // Verify - should be forbidden or not found
    assert!(
        status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
        "Should not allow access to other user's account"
    );

    // Cleanup
    common::cleanup_database(&pool);
}
