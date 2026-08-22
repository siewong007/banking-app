// Data models

use chrono::{NaiveDate, DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use bigdecimal::BigDecimal;
use std::str::FromStr;

use crate::schema::{users, passkeys, webauthn_challenges, accounts, transactions, refresh_tokens, roles, permissions, role_permissions, user_roles};

// Helper function to deserialize string to BigDecimal
fn deserialize_bigdecimal<'de, D>(deserializer: D) -> Result<BigDecimal, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    BigDecimal::from_str(&s).map_err(serde::de::Error::custom)
}

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = users)]
pub struct User {
    pub id: i64,
    pub email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<String>,
    pub date_of_birth: Option<NaiveDate>,
    pub address: Option<String>,
    pub is_active: bool,
    pub is_verified: bool,
    pub role: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = users)]
pub struct NewUser {
    pub email: String,
    pub password_hash: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<String>,
    pub date_of_birth: Option<NaiveDate>,
    pub address: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: i64,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<String>,
    pub date_of_birth: Option<NaiveDate>,
    pub address: Option<String>,
    pub is_active: bool,
    pub is_verified: bool,
    pub role: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        UserResponse {
            id: user.id.clone(),
            email: user.email,
            first_name: user.first_name,
            last_name: user.last_name,
            phone: user.phone,
            date_of_birth: user.date_of_birth,
            address: user.address,
            is_active: user.is_active,
            is_verified: user.is_verified,
            role: user.role,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

// Passkey models
#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = passkeys)]
pub struct Passkey {
    pub id: i64,
    pub user_id: i64,
    pub credential_id: String,
    pub public_key: String,
    pub counter: i64,
    pub credential_type: String,
    pub user_handle: Option<String>,
    pub name: String,
    pub created_at: Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = passkeys)]
pub struct NewPasskey {
    pub user_id: i64,
    pub credential_id: String,
    pub public_key: String,
    pub counter: i64,
    pub credential_type: String,
    pub user_handle: Option<String>,
    pub name: String,
}

// WebAuthn Challenge models
#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = webauthn_challenges)]
pub struct WebAuthnChallenge {
    pub id: i64,
    pub challenge_id: String,
    pub user_id: i64,
    pub challenge_type: String,
    pub challenge_data: String,
    pub created_at: Option<DateTime<Utc>>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = webauthn_challenges)]
pub struct NewWebAuthnChallenge {
    pub challenge_id: String,
    pub user_id: i64,
    pub challenge_type: String,
    pub challenge_data: String,
    pub expires_at: DateTime<Utc>,
}

// Account models
#[derive(Debug, Queryable, Identifiable, Associations, Serialize, Deserialize)]
#[diesel(belongs_to(User))]
#[diesel(table_name = accounts)]
pub struct Account {
    pub id: i64,
    pub user_id: i64,
    pub account_number: String,
    pub account_type: String,
    pub currency: String,
    pub balance: BigDecimal,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = accounts)]
pub struct NewAccount {
    pub user_id: i64,
    pub account_number: String,
    pub account_type: String,
    pub currency: String,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub balance: BigDecimal,
}

#[derive(Debug, Serialize)]
pub struct AccountResponse {
    pub id: i64,
    pub user_id: i64,
    pub account_number: String,
    pub account_type: String,
    pub currency: String,
    pub balance: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Account> for AccountResponse {
    fn from(account: Account) -> Self {
        AccountResponse {
            id: account.id,
            user_id: account.user_id,
            account_number: account.account_number,
            account_type: account.account_type,
            currency: account.currency,
            balance: account.balance.to_string(),
            is_active: account.is_active,
            created_at: account.created_at,
            updated_at: account.updated_at,
        }
    }
}

// Transaction models
#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = transactions)]
pub struct Transaction {
    pub id: i64,
    pub from_account_id: Option<i64>,
    pub to_account_id: Option<i64>,
    pub amount: BigDecimal,
    pub currency: String,
    pub transaction_type: String,
    pub description: Option<String>,
    pub status: String,
    pub reference_number: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = transactions)]
pub struct NewTransaction {
    pub from_account_id: Option<i64>,
    pub to_account_id: Option<i64>,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub amount: BigDecimal,
    pub currency: String,
    pub transaction_type: String,
    pub description: Option<String>,
    pub reference_number: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TransactionResponse {
    pub id: i64,
    pub from_account_id: Option<i64>,
    pub to_account_id: Option<i64>,
    pub amount: String,
    pub currency: String,
    pub transaction_type: String,
    pub description: Option<String>,
    pub status: String,
    pub reference_number: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Transaction> for TransactionResponse {
    fn from(transaction: Transaction) -> Self {
        TransactionResponse {
            id: transaction.id,
            from_account_id: transaction.from_account_id,
            to_account_id: transaction.to_account_id,
            amount: transaction.amount.to_string(),
            currency: transaction.currency,
            transaction_type: transaction.transaction_type,
            description: transaction.description,
            status: transaction.status,
            reference_number: transaction.reference_number,
            created_at: transaction.created_at,
            updated_at: transaction.updated_at,
        }
    }
}

// Audit Log models - Disabled until audit_logs table is implemented

// Refresh Token models
#[derive(Debug, Queryable, Identifiable, Associations, Serialize, Deserialize)]
#[diesel(belongs_to(User))]
#[diesel(table_name = refresh_tokens)]
pub struct RefreshToken {
    pub id: i64,
    pub user_id: i64,
    pub token_hash: String,
    pub family_id: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub is_revoked: bool,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = refresh_tokens)]
pub struct NewRefreshToken {
    pub user_id: i64,
    pub token_hash: String,
    pub family_id: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct RefreshTokenResponse {
    pub id: i64,
    pub user_id: i64,
    pub family_id: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub is_revoked: bool,
}

impl From<RefreshToken> for RefreshTokenResponse {
    fn from(token: RefreshToken) -> Self {
        RefreshTokenResponse {
            id: token.id,
            user_id: token.user_id,
            family_id: token.family_id,
            expires_at: token.expires_at,
            created_at: token.created_at,
            last_used_at: token.last_used_at,
            is_revoked: token.is_revoked,
        }
    }
}

// RBAC models
#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize, Clone)]
#[diesel(table_name = roles)]
pub struct Role {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub is_system_role: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = roles)]
pub struct NewRole {
    pub name: String,
    pub description: Option<String>,
    pub is_system_role: bool,
}

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize, Clone)]
#[diesel(table_name = permissions)]
pub struct Permission {
    pub id: i64,
    pub name: String,
    pub resource: String,
    pub action: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = permissions)]
pub struct NewPermission {
    pub name: String,
    pub resource: String,
    pub action: String,
    pub description: Option<String>,
}

#[derive(Debug, Queryable, Associations, Serialize, Deserialize)]
#[diesel(belongs_to(Role))]
#[diesel(belongs_to(Permission))]
#[diesel(table_name = role_permissions)]
pub struct RolePermission {
    pub role_id: i64,
    pub permission_id: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = role_permissions)]
pub struct NewRolePermission {
    pub role_id: i64,
    pub permission_id: i64,
}

#[derive(Debug, Queryable, Associations, Serialize, Deserialize)]
#[diesel(belongs_to(User))]
#[diesel(belongs_to(Role))]
#[diesel(table_name = user_roles)]
pub struct UserRole {
    pub user_id: i64,
    pub role_id: i64,
    pub assigned_at: DateTime<Utc>,
    pub assigned_by: Option<i64>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = user_roles)]
pub struct NewUserRole {
    pub user_id: i64,
    pub role_id: i64,
    pub assigned_by: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct UserWithRoles {
    #[serde(flatten)]
    pub user: User,
    pub roles: Vec<Role>,
    pub permissions: Vec<Permission>,
}

#[derive(Debug, Serialize)]
pub struct RoleWithPermissions {
    #[serde(flatten)]
    pub role: Role,
    pub permissions: Vec<Permission>,
}
