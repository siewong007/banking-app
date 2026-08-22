// WebAuthn Passkey Authentication Handlers
//
// This module implements the WebAuthn/FIDO2 passkey authentication flow:
//
// REGISTRATION FLOW:
// 1. User clicks "Create account / Register with Passkey"
// 2. Frontend calls /register/start to get server challenge
// 3. Frontend calls navigator.credentials.create() with challenge
// 4. Device creates key pair (private key NEVER leaves device)
// 5. Frontend sends public key + credential ID to /register/finish
// 6. Server stores public key and completes registration
//
// AUTHENTICATION FLOW:
// 1. User clicks "Sign in with Passkey"
// 2. Frontend calls /authenticate/start to get challenge + allowed credentials
// 3. Frontend calls navigator.credentials.get() with challenge
// 4. User proves presence (Touch ID / Face ID / PIN)
// 5. Device signs challenge with private key (private key stays on device)
// 6. Frontend sends signed assertion to /authenticate/finish
// 7. Server verifies signature using stored public key
// 8. If valid, server creates JWT session token
// 9. User is logged in

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::{Duration, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use webauthn_rs::prelude::*;
use base64::{Engine as _, engine::general_purpose};

use crate::auth_middleware::AuthUser;
use crate::db::DbPool;
use crate::models::{NewPasskey, NewWebAuthnChallenge, Passkey, User, WebAuthnChallenge};
use crate::schema::{passkeys, users, webauthn_challenges};

// ============================================================================
// WebAuthn Configuration
// ============================================================================

/// Initialize WebAuthn configuration with RP (Relying Party) settings
fn get_webauthn() -> Webauthn {
    let rp_id = std::env::var("BANKING_WEBAUTHN__RP_ID")
        .or_else(|_| std::env::var("WEBAUTHN_RP_ID"))
        .unwrap_or_else(|_| "localhost".to_string());
    let rp_origin = Url::parse(&std::env::var("BANKING_WEBAUTHN__RP_ORIGIN")
        .or_else(|_| std::env::var("WEBAUTHN_RP_ORIGIN"))
        .unwrap_or_else(|_| "http://localhost".to_string()))
        .expect("Invalid RP origin URL");

    let builder = WebauthnBuilder::new(&rp_id, &rp_origin)
        .expect("Invalid WebAuthn configuration");

    builder.build().expect("Failed to build WebAuthn")
}

// ============================================================================
// API Response Types
// ============================================================================

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ChallengeResponse<T> {
    pub challenge_id: String,
    pub options: T,
}

// ============================================================================
// Request/Response Types
// ============================================================================

/// Request to start passkey registration
/// Frontend sends this after user clicks "Add new passkey"
#[derive(Debug, Deserialize)]
pub struct RegisterStartRequest {
    pub passkey_name: Option<String>,
}

/// Request to complete passkey registration
/// Frontend sends this with the credential from navigator.credentials.create()
#[derive(Debug, Deserialize)]
pub struct RegisterFinishRequest {
    pub challenge_id: String,
    pub credential: RegisterPublicKeyCredential,
    pub name: Option<String>,
}

/// Request to start passkey authentication
/// Frontend sends this when user clicks "Sign in with Passkey"
#[derive(Debug, Deserialize)]
pub struct AuthStartRequest {
    pub email: String,
}

/// Request to complete passkey authentication
/// Frontend sends this with the signed assertion from navigator.credentials.get()
#[derive(Debug, Deserialize)]
pub struct AuthFinishRequest {
    pub challenge_id: String,
    pub credential: PublicKeyCredential,
}

/// Response for successful authentication
#[derive(Debug, Serialize)]
pub struct AuthSuccessResponse {
    pub token: String,
    pub user: crate::models::UserResponse,
}

/// Passkey item for listing user's passkeys
#[derive(Debug, Serialize)]
pub struct PasskeyListItem {
    pub id: String,
    pub name: String,
    pub created_at: Option<chrono::DateTime<Utc>>,
    pub last_used_at: Option<chrono::DateTime<Utc>>,
}

// ============================================================================
// REGISTRATION FLOW HANDLERS
// ============================================================================

/// Step 1 of Registration: Generate Challenge
///
/// Flow:
/// 1. User (already logged in) clicks "Add new passkey"
/// 2. Frontend calls this endpoint (user_id extracted from JWT)
/// 3. Server generates a cryptographic challenge
/// 4. Server stores challenge in database (expires in 5 minutes)
/// 5. Returns challenge + options for navigator.credentials.create()
///
/// POST /api/v1/webauthn/register/start
/// Body: { "passkey_name": "optional name" }
/// Returns: { challenge_id, options }
pub async fn register_start(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
    Json(_req): Json<RegisterStartRequest>,
) -> Result<Json<ApiResponse<ChallengeResponse<CreationChallengeResponse>>>, (StatusCode, Json<ApiResponse<()>>)> {
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Database connection error: {}", e),
            }),
        )
    })?;

    // Step 1: Get user from authenticated JWT claims
    let user = users::table
        .find(&claims.sub)
        .first::<User>(&mut conn)
        .map_err(|e| {
            eprintln!("Failed to find user with ID {} from JWT claims: {:?}", claims.sub, e);
            (
                StatusCode::UNAUTHORIZED,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "You must be logged in to register a passkey".to_string(),
                }),
            )
        })?;

    // Step 1.5: Check if user is active
    if !user.is_active {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Account is inactive. Please contact support.".to_string(),
            }),
        ));
    }

    let webauthn = get_webauthn();

    // Step 2: Generate WebAuthn registration challenge
    // Convert user.id (i64) to a Uuid for WebAuthn user handle
    let user_uuid = Uuid::from_u64_pair(user.id as u64, 0);

    let (ccr, reg_state) = webauthn
        .start_passkey_registration(
            user_uuid,
            &user.email,
            &format!("{} {}", user.first_name, user.last_name),
            None,
        )
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to generate challenge: {}", e),
                }),
            )
        })?;

    // Step 3: Store challenge in database with 5-minute expiration
    let challenge_id = uuid::Uuid::new_v4().to_string();
    let challenge_data = serde_json::to_string(&reg_state).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to serialize challenge: {}", e),
            }),
        )
    })?;

    let new_challenge = NewWebAuthnChallenge {
        challenge_id: challenge_id.clone(),
        user_id: user.id.clone(),
        challenge_type: "registration".to_string(),
        challenge_data,
        expires_at: Utc::now() + Duration::minutes(5),
    };

    diesel::insert_into(webauthn_challenges::table)
        .values(&new_challenge)
        .execute(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to store challenge: {}", e),
                }),
            )
        })?;

    // Step 4: Return challenge and options to frontend
    Ok(Json(ApiResponse {
        success: true,
        data: Some(ChallengeResponse {
            challenge_id,
            options: ccr,
        }),
        message: "Registration challenge generated. Use with navigator.credentials.create()".to_string(),
    }))
}

/// Step 2 of Registration: Verify and Store Passkey
///
/// Flow:
/// 1. Frontend called navigator.credentials.create() with challenge
/// 2. Device created key pair (private key NEVER leaves device)
/// 3. Frontend sends public key + credential ID to this endpoint
/// 4. Server verifies the credential against stored challenge
/// 5. Server stores public key in database
/// 6. Challenge is deleted (single use only)
/// 7. Registration complete!
///
/// POST /api/v1/webauthn/register/finish
/// Body: { "challenge_id": "uuid", "credential": {...}, "name": "optional" }
/// Returns: { success: true, message: "Passkey registered" }
pub async fn register_finish(
    State(pool): State<DbPool>,
    Json(req): Json<RegisterFinishRequest>,
) -> Result<Json<ApiResponse<String>>, (StatusCode, Json<ApiResponse<()>>)> {
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Database connection error: {}", e),
            }),
        )
    })?;

    // Step 1: Retrieve the stored challenge
    let challenge = webauthn_challenges::table
        .filter(webauthn_challenges::challenge_id.eq(&req.challenge_id))
        .filter(webauthn_challenges::challenge_type.eq("registration"))
        .first::<WebAuthnChallenge>(&mut conn)
        .map_err(|_| {
            (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Challenge not found. It may have expired or already been used.".to_string(),
                }),
            )
        })?;

    // Step 2: Verify challenge hasn't expired (5-minute window)
    if challenge.expires_at < Utc::now() {
        diesel::delete(webauthn_challenges::table.find(&challenge.id))
            .execute(&mut conn)
            .ok();

        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Challenge has expired. Please start registration again.".to_string(),
            }),
        ));
    }

    // Step 3: Deserialize the stored registration state
    let reg_state: PasskeyRegistration = serde_json::from_str(&challenge.challenge_data)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to deserialize stored challenge: {}", e),
                }),
            )
        })?;

    let webauthn = get_webauthn();

    // Step 4: Verify the credential signature against the challenge
    // This proves the device has the private key
    let passkey = webauthn
        .finish_passkey_registration(&req.credential, &reg_state)
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Credential verification failed: {}", e),
                }),
            )
        })?;

    // Step 5: Store the PUBLIC key in database (private key never leaves device)
    let cred_id_bytes = passkey.cred_id().as_ref().to_vec();
    let new_passkey = NewPasskey {
        user_id: challenge.user_id.clone(),
        credential_id: general_purpose::STANDARD.encode(&cred_id_bytes),
        public_key: serde_json::to_string(&passkey).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to serialize public key: {}", e),
                }),
            )
        })?,
        counter: 0,
        credential_type: "public-key".to_string(),
        user_handle: None,
        name: req.name.unwrap_or_else(|| format!("Passkey {}", Utc::now().format("%Y-%m-%d %H:%M"))),
    };

    diesel::insert_into(passkeys::table)
        .values(&new_passkey)
        .execute(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to store passkey in database: {}", e),
                }),
            )
        })?;

    // Step 6: Delete the challenge (single use only)
    diesel::delete(webauthn_challenges::table.find(&challenge.id))
        .execute(&mut conn)
        .ok();

    Ok(Json(ApiResponse {
        success: true,
        data: Some("Passkey registered successfully".to_string()),
        message: "Passkey registered successfully. You can now sign in with this passkey.".to_string(),
    }))
}

// ============================================================================
// AUTHENTICATION FLOW HANDLERS
// ============================================================================

/// Step 1 of Authentication: Generate Challenge
///
/// Flow:
/// 1. User clicks "Sign in with Passkey"
/// 2. Frontend calls this endpoint with user's email
/// 3. Server looks up user's registered passkeys (public keys)
/// 4. Server generates authentication challenge
/// 5. Server stores challenge in database (expires in 5 minutes)
/// 6. Returns challenge + options for navigator.credentials.get()
///
/// POST /api/v1/webauthn/authenticate/start
/// Body: { "email": "user@example.com" }
/// Returns: { challenge_id, options }
pub async fn authenticate_start(
    State(pool): State<DbPool>,
    Json(req): Json<AuthStartRequest>,
) -> Result<Json<ApiResponse<ChallengeResponse<RequestChallengeResponse>>>, (StatusCode, Json<ApiResponse<()>>)> {
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Database connection error: {}", e),
            }),
        )
    })?;

    // Step 1: Find user by email
    let user = users::table
        .filter(users::email.eq(&req.email))
        .first::<User>(&mut conn)
        .map_err(|e| {
            eprintln!("Failed to find user with email {}: {:?}", req.email, e);
            (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "No account found with this email".to_string(),
                }),
            )
        })?;

    // Step 1.5: Check if user is active
    if !user.is_active {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Account is inactive. Please contact support.".to_string(),
            }),
        ));
    }

    // Step 2: Get user's registered passkeys from database
    let user_passkeys = passkeys::table
        .filter(passkeys::user_id.eq(&user.id))
        .load::<Passkey>(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to fetch passkeys: {}", e),
                }),
            )
        })?;

    if user_passkeys.is_empty() {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "No passkeys registered. Please register a passkey first.".to_string(),
            }),
        ));
    }

    // Step 3: Convert stored public keys to WebAuthn format
    let allowed_credentials: Vec<webauthn_rs::prelude::Passkey> = user_passkeys
        .iter()
        .filter_map(|pk| {
            serde_json::from_str::<webauthn_rs::prelude::Passkey>(&pk.public_key).ok()
        })
        .collect();

    if allowed_credentials.is_empty() {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Failed to parse stored passkeys. Please contact support.".to_string(),
            }),
        ));
    }

    let webauthn = get_webauthn();

    // Step 4: Generate authentication challenge
    // This challenge will be signed by the user's private key on their device
    let (rcr, auth_state) = webauthn
        .start_passkey_authentication(&allowed_credentials)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to generate authentication challenge: {}", e),
                }),
            )
        })?;

    // Step 5: Store challenge in database with 5-minute expiration
    let challenge_id = uuid::Uuid::new_v4().to_string();
    let challenge_data = serde_json::to_string(&auth_state).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to serialize challenge: {}", e),
            }),
        )
    })?;

    let new_challenge = NewWebAuthnChallenge {
        challenge_id: challenge_id.clone(),
        user_id: user.id.clone(),
        challenge_type: "authentication".to_string(),
        challenge_data,
        expires_at: Utc::now() + Duration::minutes(5),
    };

    diesel::insert_into(webauthn_challenges::table)
        .values(&new_challenge)
        .execute(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to store challenge: {}", e),
                }),
            )
        })?;

    // Step 6: Return challenge and options to frontend
    Ok(Json(ApiResponse {
        success: true,
        data: Some(ChallengeResponse {
            challenge_id,
            options: rcr,
        }),
        message: "Authentication challenge generated. Use with navigator.credentials.get()".to_string(),
    }))
}

/// Step 2 of Authentication: Verify Signature and Create Session
///
/// Flow:
/// 1. Frontend called navigator.credentials.get() with challenge
/// 2. User proved presence (Touch ID / Face ID / PIN)
/// 3. Device signed challenge with PRIVATE key (key never leaves device)
/// 4. Frontend sends signed assertion to this endpoint
/// 5. Server retrieves stored challenge
/// 6. Server verifies signature using stored PUBLIC key
/// 7. If valid, server creates JWT session token
/// 8. Challenge is deleted (single use only)
/// 9. User is logged in!
///
/// POST /api/v1/webauthn/authenticate/finish
/// Body: { "challenge_id": "uuid", "credential": {...} }
/// Returns: { token: "jwt", user: {...} }
pub async fn authenticate_finish(
    State(pool): State<DbPool>,
    Json(req): Json<AuthFinishRequest>,
) -> Result<Json<ApiResponse<AuthSuccessResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Database connection error: {}", e),
            }),
        )
    })?;

    // Step 1: Retrieve the stored challenge
    let challenge = webauthn_challenges::table
        .filter(webauthn_challenges::challenge_id.eq(&req.challenge_id))
        .filter(webauthn_challenges::challenge_type.eq("authentication"))
        .first::<WebAuthnChallenge>(&mut conn)
        .map_err(|_| {
            (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Challenge not found. It may have expired or already been used.".to_string(),
                }),
            )
        })?;

    // Step 2: Verify challenge hasn't expired (5-minute window)
    if challenge.expires_at < Utc::now() {
        diesel::delete(webauthn_challenges::table.find(&challenge.id))
            .execute(&mut conn)
            .ok();

        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Challenge has expired. Please try signing in again.".to_string(),
            }),
        ));
    }

    // Step 3: Deserialize the stored authentication state
    let auth_state: PasskeyAuthentication = serde_json::from_str(&challenge.challenge_data)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to deserialize stored challenge: {}", e),
                }),
            )
        })?;

    let webauthn = get_webauthn();

    // Step 4: Verify the signed assertion using stored PUBLIC key
    // This proves the user has the PRIVATE key on their device
    let auth_result = webauthn
        .finish_passkey_authentication(&req.credential, &auth_state)
        .map_err(|e| {
            (
                StatusCode::UNAUTHORIZED,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Authentication failed: {}", e),
                }),
            )
        })?;

    // Step 5: Update passkey usage counter and last used timestamp
    // Counter prevents replay attacks
    let cred_id_bytes = auth_result.cred_id().as_ref().to_vec();
    let credential_id = general_purpose::STANDARD.encode(&cred_id_bytes);

    let updated_rows = diesel::update(
        passkeys::table
            .filter(passkeys::credential_id.eq(&credential_id))
            .filter(passkeys::user_id.eq(&challenge.user_id))
    )
    .set((
        passkeys::counter.eq(auth_result.counter() as i64),
        passkeys::last_used_at.eq(Some(Utc::now())),
    ))
    .execute(&mut conn)
    .map_err(|e| {
        eprintln!("Failed to update passkey counter for credential_id {}: {:?}", credential_id, e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to update passkey usage: {}", e),
            }),
        )
    })?;

    if updated_rows == 0 {
        eprintln!("Warning: No passkey was updated for credential_id {} and user_id {}", credential_id, challenge.user_id);
    }

    // Step 6: Get user details
    let user = users::table
        .find(&challenge.user_id)
        .first::<User>(&mut conn)
        .map_err(|e| {
            eprintln!("Failed to find user with ID {}: {:?}", challenge.user_id, e);
            (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "User not found".to_string(),
                }),
            )
        })?;

    // Step 6.5: Check if user is active
    if !user.is_active {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Account is inactive. Please contact support.".to_string(),
            }),
        ));
    }

    // Step 7: Create JWT session token
    let token = crate::jwt::create_jwt(user.id, user.email.clone(), user.role.clone())
        .map_err(|e| {
            eprintln!("Failed to create JWT token for user {}: {:?}", user.id, e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Failed to create session token".to_string(),
                }),
            )
        })?;

    // Step 8: Delete the challenge (single use only)
    diesel::delete(webauthn_challenges::table.find(&challenge.id))
        .execute(&mut conn)
        .ok();

    let user_response = crate::models::UserResponse::from(user);

    // Step 9: Return token and user info - User is now logged in!
    Ok(Json(ApiResponse {
        success: true,
        data: Some(AuthSuccessResponse {
            token,
            user: user_response,
        }),
        message: "Authentication successful. You are now signed in.".to_string(),
    }))
}

// ============================================================================
// PASSKEY MANAGEMENT HANDLERS
// ============================================================================

/// List all passkeys for a specific user
///
/// GET /api/v1/webauthn/passkeys/:user_id
/// Returns: Array of passkey items with metadata
pub async fn list_passkeys(
    State(pool): State<DbPool>,
    Path(user_id): Path<i64>,
) -> Result<Json<ApiResponse<Vec<PasskeyListItem>>>, (StatusCode, Json<ApiResponse<()>>)> {
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Database error: {}", e),
            }),
        )
    })?;

    let user_passkeys = passkeys::table
        .filter(passkeys::user_id.eq(user_id))
        .load::<Passkey>(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to fetch passkeys: {}", e),
                }),
            )
        })?;

    let passkey_list: Vec<PasskeyListItem> = user_passkeys
        .into_iter()
        .map(|pk| PasskeyListItem {
            id: pk.id.to_string(),
            name: pk.name,
            created_at: pk.created_at,
            last_used_at: pk.last_used_at,
        })
        .collect();

    Ok(Json(ApiResponse {
        success: true,
        data: Some(passkey_list),
        message: "Passkeys fetched successfully".to_string(),
    }))
}

/// List passkeys for the authenticated user
///
/// GET /api/v1/webauthn/passkeys
/// Returns: Array of passkey items for current user
pub async fn list_user_passkeys(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
) -> Result<Json<ApiResponse<Vec<PasskeyListItem>>>, (StatusCode, Json<ApiResponse<()>>)> {
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Database error: {}", e),
            }),
        )
    })?;

    let user_id = &claims.sub;

    let user_passkeys = passkeys::table
        .filter(passkeys::user_id.eq(user_id))
        .load::<Passkey>(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to fetch passkeys: {}", e),
                }),
            )
        })?;

    let passkey_list: Vec<PasskeyListItem> = user_passkeys
        .into_iter()
        .map(|pk| PasskeyListItem {
            id: pk.id.to_string(),
            name: pk.name,
            created_at: pk.created_at,
            last_used_at: pk.last_used_at,
        })
        .collect();

    Ok(Json(ApiResponse {
        success: true,
        data: Some(passkey_list),
        message: "Passkeys fetched successfully".to_string(),
    }))
}

/// Delete a passkey for the authenticated user
///
/// DELETE /api/v1/webauthn/passkeys/:id
/// Returns: Success message
pub async fn delete_user_passkey(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
    Path(passkey_id): Path<i64>,
) -> Result<Json<ApiResponse<String>>, (StatusCode, Json<ApiResponse<()>>)> {
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Database error: {}", e),
            }),
        )
    })?;

    let user_id = &claims.sub;

    let deleted = diesel::delete(
        passkeys::table
            .filter(passkeys::id.eq(passkey_id))
            .filter(passkeys::user_id.eq(user_id)),
    )
    .execute(&mut conn)
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to delete passkey: {}", e),
            }),
        )
    })?;

    if deleted == 0 {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Passkey not found".to_string(),
            }),
        ));
    }

    Ok(Json(ApiResponse {
        success: true,
        data: Some("Passkey deleted successfully".to_string()),
        message: "Passkey deleted successfully".to_string(),
    }))
}

/// Get passkey registration status for authenticated user
///
/// GET /api/v1/webauthn/passkeys/status
/// Returns: { has_passkeys: bool, passkey_count: number, webauthn_supported: bool }
pub async fn get_passkey_status(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<ApiResponse<()>>)> {
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Database error: {}", e),
            }),
        )
    })?;

    let user_id = &claims.sub;

    let count: i64 = passkeys::table
        .filter(passkeys::user_id.eq(user_id))
        .count()
        .get_result(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to count passkeys: {}", e),
                }),
            )
        })?;

    let status = serde_json::json!({
        "has_passkeys": count > 0,
        "passkey_count": count,
        "webauthn_supported": true,
    });

    Ok(Json(ApiResponse {
        success: true,
        data: Some(status),
        message: "Passkey status retrieved successfully".to_string(),
    }))
}

/// Delete a specific passkey for a user (admin endpoint)
///
/// DELETE /api/v1/webauthn/passkeys/:user_id/:passkey_id
/// Returns: Success message
pub async fn delete_passkey(
    State(pool): State<DbPool>,
    Path((user_id, passkey_id)): Path<(i64, i64)>,
) -> Result<Json<ApiResponse<String>>, (StatusCode, Json<ApiResponse<()>>)> {
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Database error: {}", e),
            }),
        )
    })?;

    let deleted = diesel::delete(
        passkeys::table
            .filter(passkeys::id.eq(passkey_id))
            .filter(passkeys::user_id.eq(user_id)),
    )
    .execute(&mut conn)
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to delete passkey: {}", e),
            }),
        )
    })?;

    if deleted == 0 {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Passkey not found".to_string(),
            }),
        ));
    }

    Ok(Json(ApiResponse {
        success: true,
        data: Some("Passkey deleted successfully".to_string()),
        message: "Passkey deleted successfully".to_string(),
    }))
}
