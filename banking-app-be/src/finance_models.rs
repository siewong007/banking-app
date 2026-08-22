// Finance-related data models

use chrono::{NaiveDate, NaiveTime, DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use bigdecimal::BigDecimal;
use std::str::FromStr;
use diesel::prelude::*;

use crate::schema::{
    expense_categories, transaction_categories, merchant_mappings, budgets, budget_periods,
    bills, bill_payments, recurring_transactions, financial_goals, goal_milestones,
    savings_rules, goal_contributions, debts, debt_payments, user_assets, user_liabilities,
    net_worth_snapshots, notification_preferences, notifications, subscriptions,
    investment_assets, dividends, asset_allocation_targets, financial_events,
    tax_categories, tax_deductions, credit_scores, insurance_policies, insurance_claims,
    documents, exchange_rates, income_sources, financial_health_scores,
};

// Helper function to deserialize string to BigDecimal
fn deserialize_bigdecimal<'de, D>(deserializer: D) -> Result<BigDecimal, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    BigDecimal::from_str(&s).map_err(serde::de::Error::custom)
}

fn deserialize_bigdecimal_option<'de, D>(deserializer: D) -> Result<Option<BigDecimal>, D::Error>
where
    D: Deserializer<'de>,
{
    let opt: Option<String> = Option::deserialize(deserializer)?;
    match opt {
        Some(s) => BigDecimal::from_str(&s)
            .map(Some)
            .map_err(serde::de::Error::custom),
        None => Ok(None),
    }
}

// ============================================================================
// Expense Categories
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize, Clone)]
#[diesel(table_name = expense_categories)]
pub struct ExpenseCategory {
    pub id: i64,
    pub user_id: Option<i64>,
    pub name: String,
    pub parent_category_id: Option<i64>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub is_system: bool,
    pub is_income: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = expense_categories)]
pub struct NewExpenseCategory {
    pub user_id: Option<i64>,
    pub name: String,
    pub parent_category_id: Option<i64>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub is_system: bool,
    pub is_income: bool,
}

#[derive(Debug, AsChangeset, Deserialize)]
#[diesel(table_name = expense_categories)]
pub struct UpdateExpenseCategory {
    pub name: Option<String>,
    pub parent_category_id: Option<i64>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub is_income: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ExpenseCategoryResponse {
    pub id: i64,
    pub user_id: Option<i64>,
    pub name: String,
    pub parent_category_id: Option<i64>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub is_system: bool,
    pub is_income: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ExpenseCategory> for ExpenseCategoryResponse {
    fn from(cat: ExpenseCategory) -> Self {
        Self {
            id: cat.id,
            user_id: cat.user_id,
            name: cat.name,
            parent_category_id: cat.parent_category_id,
            icon: cat.icon,
            color: cat.color,
            is_system: cat.is_system,
            is_income: cat.is_income,
            created_at: cat.created_at,
            updated_at: cat.updated_at,
        }
    }
}

// ============================================================================
// Transaction Categories (for split transactions)
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = transaction_categories)]
pub struct TransactionCategory {
    pub id: i64,
    pub transaction_id: i64,
    pub category_id: i64,
    pub amount: BigDecimal,
    pub is_auto_categorized: bool,
    pub confidence_score: Option<BigDecimal>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = transaction_categories)]
pub struct NewTransactionCategory {
    pub transaction_id: i64,
    pub category_id: i64,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub amount: BigDecimal,
    pub is_auto_categorized: bool,
    pub confidence_score: Option<BigDecimal>,
}

// ============================================================================
// Merchant Mappings
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = merchant_mappings)]
pub struct MerchantMapping {
    pub id: i64,
    pub user_id: Option<i64>,
    pub merchant_name: String,
    pub merchant_pattern: Option<String>,
    pub category_id: i64,
    pub is_global: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = merchant_mappings)]
pub struct NewMerchantMapping {
    pub user_id: Option<i64>,
    pub merchant_name: String,
    pub merchant_pattern: Option<String>,
    pub category_id: i64,
    pub is_global: bool,
}

// ============================================================================
// Budgets
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = budgets)]
pub struct Budget {
    pub id: i64,
    pub user_id: i64,
    pub category_id: Option<i64>,
    pub name: String,
    pub amount: BigDecimal,
    pub currency: String,
    pub cycle_type: String,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub rollover_unused: bool,
    pub alert_threshold: BigDecimal,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = budgets)]
pub struct NewBudget {
    pub user_id: i64,
    pub category_id: Option<i64>,
    pub name: String,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub amount: BigDecimal,
    pub currency: String,
    pub cycle_type: String,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub rollover_unused: bool,
    pub alert_threshold: BigDecimal,
}

#[derive(Debug, AsChangeset, Deserialize)]
#[diesel(table_name = budgets)]
pub struct UpdateBudget {
    pub category_id: Option<i64>,
    pub name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub amount: Option<BigDecimal>,
    pub currency: Option<String>,
    pub cycle_type: Option<String>,
    pub end_date: Option<NaiveDate>,
    pub rollover_unused: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub alert_threshold: Option<BigDecimal>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct BudgetResponse {
    pub id: i64,
    pub user_id: i64,
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    pub name: String,
    pub amount: String,
    pub currency: String,
    pub cycle_type: String,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub rollover_unused: bool,
    pub alert_threshold: String,
    pub is_active: bool,
    pub spent: String,
    pub remaining: String,
    pub percentage_used: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ============================================================================
// Budget Periods
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = budget_periods)]
pub struct BudgetPeriod {
    pub id: i64,
    pub budget_id: i64,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub budgeted_amount: BigDecimal,
    pub actual_amount: BigDecimal,
    pub rollover_amount: BigDecimal,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = budget_periods)]
pub struct NewBudgetPeriod {
    pub budget_id: i64,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub budgeted_amount: BigDecimal,
    pub actual_amount: BigDecimal,
    pub rollover_amount: BigDecimal,
    pub status: String,
}

// ============================================================================
// Bills
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = bills)]
pub struct Bill {
    pub id: i64,
    pub user_id: i64,
    pub account_id: Option<i64>,
    pub payee_name: String,
    pub category_id: Option<i64>,
    pub amount: BigDecimal,
    pub currency: String,
    pub due_day_of_month: Option<i32>,
    pub frequency: String,
    pub next_due_date: NaiveDate,
    pub reminder_days_before: i32,
    pub auto_pay_enabled: bool,
    pub auto_pay_account_id: Option<i64>,
    pub website_url: Option<String>,
    pub notes: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = bills)]
pub struct NewBill {
    pub user_id: i64,
    pub account_id: Option<i64>,
    pub payee_name: String,
    pub category_id: Option<i64>,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub amount: BigDecimal,
    pub currency: String,
    pub due_day_of_month: Option<i32>,
    pub frequency: String,
    pub next_due_date: NaiveDate,
    pub reminder_days_before: i32,
    pub auto_pay_enabled: bool,
    pub auto_pay_account_id: Option<i64>,
    pub website_url: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, AsChangeset, Deserialize)]
#[diesel(table_name = bills)]
pub struct UpdateBill {
    pub payee_name: Option<String>,
    pub category_id: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub amount: Option<BigDecimal>,
    pub due_day_of_month: Option<i32>,
    pub frequency: Option<String>,
    pub next_due_date: Option<NaiveDate>,
    pub reminder_days_before: Option<i32>,
    pub auto_pay_enabled: Option<bool>,
    pub auto_pay_account_id: Option<i64>,
    pub website_url: Option<String>,
    pub notes: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct BillResponse {
    pub id: i64,
    pub user_id: i64,
    pub account_id: Option<i64>,
    pub payee_name: String,
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    pub amount: String,
    pub currency: String,
    pub due_day_of_month: Option<i32>,
    pub frequency: String,
    pub next_due_date: NaiveDate,
    pub reminder_days_before: i32,
    pub auto_pay_enabled: bool,
    pub auto_pay_account_id: Option<i64>,
    pub website_url: Option<String>,
    pub notes: Option<String>,
    pub is_active: bool,
    pub days_until_due: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ============================================================================
// Bill Payments
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = bill_payments)]
pub struct BillPayment {
    pub id: i64,
    pub bill_id: i64,
    pub transaction_id: Option<i64>,
    pub due_date: NaiveDate,
    pub paid_date: Option<NaiveDate>,
    pub amount_due: BigDecimal,
    pub amount_paid: Option<BigDecimal>,
    pub status: String,
    pub payment_method: Option<String>,
    pub confirmation_number: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = bill_payments)]
pub struct NewBillPayment {
    pub bill_id: i64,
    pub transaction_id: Option<i64>,
    pub due_date: NaiveDate,
    pub paid_date: Option<NaiveDate>,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub amount_due: BigDecimal,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub amount_paid: Option<BigDecimal>,
    pub status: String,
    pub payment_method: Option<String>,
    pub confirmation_number: Option<String>,
    pub notes: Option<String>,
}

// ============================================================================
// Recurring Transactions
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = recurring_transactions)]
pub struct RecurringTransaction {
    pub id: i64,
    pub user_id: i64,
    pub from_account_id: Option<i64>,
    pub to_account_id: Option<i64>,
    pub amount: BigDecimal,
    pub currency: String,
    pub transaction_type: String,
    pub description: Option<String>,
    pub category_id: Option<i64>,
    pub frequency: String,
    pub next_occurrence: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub occurrences_remaining: Option<i32>,
    pub is_active: bool,
    pub last_executed: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = recurring_transactions)]
pub struct NewRecurringTransaction {
    pub user_id: i64,
    pub from_account_id: Option<i64>,
    pub to_account_id: Option<i64>,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub amount: BigDecimal,
    pub currency: String,
    pub transaction_type: String,
    pub description: Option<String>,
    pub category_id: Option<i64>,
    pub frequency: String,
    pub next_occurrence: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub occurrences_remaining: Option<i32>,
}

// ============================================================================
// Financial Goals
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = financial_goals)]
pub struct FinancialGoal {
    pub id: i64,
    pub user_id: i64,
    pub account_id: Option<i64>,
    pub name: String,
    pub description: Option<String>,
    pub goal_type: String,
    pub target_amount: BigDecimal,
    pub current_amount: BigDecimal,
    pub currency: String,
    pub target_date: Option<NaiveDate>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub priority: i32,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = financial_goals)]
pub struct NewFinancialGoal {
    pub user_id: i64,
    pub account_id: Option<i64>,
    pub name: String,
    pub description: Option<String>,
    pub goal_type: String,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub target_amount: BigDecimal,
    pub currency: String,
    pub target_date: Option<NaiveDate>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub priority: i32,
}

#[derive(Debug, AsChangeset, Deserialize)]
#[diesel(table_name = financial_goals)]
pub struct UpdateFinancialGoal {
    pub name: Option<String>,
    pub description: Option<String>,
    pub goal_type: Option<String>,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub target_amount: Option<BigDecimal>,
    pub target_date: Option<NaiveDate>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub priority: Option<i32>,
    pub status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct FinancialGoalResponse {
    pub id: i64,
    pub user_id: i64,
    pub account_id: Option<i64>,
    pub name: String,
    pub description: Option<String>,
    pub goal_type: String,
    pub target_amount: String,
    pub current_amount: String,
    pub currency: String,
    pub target_date: Option<NaiveDate>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub priority: i32,
    pub status: String,
    pub progress_percentage: f64,
    pub days_remaining: Option<i64>,
    pub monthly_needed: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ============================================================================
// Goal Milestones
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = goal_milestones)]
pub struct GoalMilestone {
    pub id: i64,
    pub goal_id: i64,
    pub name: String,
    pub target_amount: BigDecimal,
    pub target_percentage: Option<BigDecimal>,
    pub target_date: Option<NaiveDate>,
    pub achieved_date: Option<NaiveDate>,
    pub is_achieved: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = goal_milestones)]
pub struct NewGoalMilestone {
    pub goal_id: i64,
    pub name: String,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub target_amount: BigDecimal,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub target_percentage: Option<BigDecimal>,
    pub target_date: Option<NaiveDate>,
}

// ============================================================================
// Savings Rules
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = savings_rules)]
pub struct SavingsRule {
    pub id: i64,
    pub user_id: i64,
    pub goal_id: Option<i64>,
    pub source_account_id: i64,
    pub destination_account_id: i64,
    pub rule_type: String,
    pub amount: Option<BigDecimal>,
    pub percentage: Option<BigDecimal>,
    pub round_up_to: BigDecimal,
    pub max_per_transaction: Option<BigDecimal>,
    pub max_per_month: Option<BigDecimal>,
    pub is_active: bool,
    pub total_saved: BigDecimal,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = savings_rules)]
pub struct NewSavingsRule {
    pub user_id: i64,
    pub goal_id: Option<i64>,
    pub source_account_id: i64,
    pub destination_account_id: i64,
    pub rule_type: String,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub amount: Option<BigDecimal>,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub percentage: Option<BigDecimal>,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub round_up_to: BigDecimal,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub max_per_transaction: Option<BigDecimal>,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub max_per_month: Option<BigDecimal>,
}

// ============================================================================
// Goal Contributions
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = goal_contributions)]
pub struct GoalContribution {
    pub id: i64,
    pub goal_id: i64,
    pub transaction_id: Option<i64>,
    pub savings_rule_id: Option<i64>,
    pub amount: BigDecimal,
    pub contribution_type: String,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = goal_contributions)]
pub struct NewGoalContribution {
    pub goal_id: i64,
    pub transaction_id: Option<i64>,
    pub savings_rule_id: Option<i64>,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub amount: BigDecimal,
    pub contribution_type: String,
    pub notes: Option<String>,
}

// ============================================================================
// Debts
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = debts)]
pub struct Debt {
    pub id: i64,
    pub user_id: i64,
    pub account_id: Option<i64>,
    pub debt_type: String,
    pub creditor_name: String,
    pub original_amount: BigDecimal,
    pub current_balance: BigDecimal,
    pub currency: String,
    pub interest_rate: BigDecimal,
    pub minimum_payment: BigDecimal,
    pub payment_due_day: Option<i32>,
    pub start_date: NaiveDate,
    pub expected_payoff_date: Option<NaiveDate>,
    pub is_active: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = debts)]
pub struct NewDebt {
    pub user_id: i64,
    pub account_id: Option<i64>,
    pub debt_type: String,
    pub creditor_name: String,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub original_amount: BigDecimal,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub current_balance: BigDecimal,
    pub currency: String,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub interest_rate: BigDecimal,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub minimum_payment: BigDecimal,
    pub payment_due_day: Option<i32>,
    pub start_date: NaiveDate,
    pub expected_payoff_date: Option<NaiveDate>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DebtResponse {
    pub id: i64,
    pub user_id: i64,
    pub debt_type: String,
    pub creditor_name: String,
    pub original_amount: String,
    pub current_balance: String,
    pub currency: String,
    pub interest_rate: String,
    pub interest_rate_display: String, // e.g., "18.99%"
    pub minimum_payment: String,
    pub payment_due_day: Option<i32>,
    pub start_date: NaiveDate,
    pub expected_payoff_date: Option<NaiveDate>,
    pub is_active: bool,
    pub paid_off_percentage: f64,
    pub total_paid: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ============================================================================
// Debt Payments
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = debt_payments)]
pub struct DebtPayment {
    pub id: i64,
    pub debt_id: i64,
    pub transaction_id: Option<i64>,
    pub payment_date: NaiveDate,
    pub amount: BigDecimal,
    pub principal_paid: BigDecimal,
    pub interest_paid: BigDecimal,
    pub fees_paid: BigDecimal,
    pub balance_after: BigDecimal,
    pub payment_type: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = debt_payments)]
pub struct NewDebtPayment {
    pub debt_id: i64,
    pub transaction_id: Option<i64>,
    pub payment_date: NaiveDate,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub amount: BigDecimal,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub principal_paid: BigDecimal,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub interest_paid: BigDecimal,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub fees_paid: BigDecimal,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub balance_after: BigDecimal,
    pub payment_type: String,
}

// ============================================================================
// User Assets (Non-investment)
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = user_assets)]
pub struct UserAsset {
    pub id: i64,
    pub user_id: i64,
    pub asset_type: String,
    pub name: String,
    pub description: Option<String>,
    pub estimated_value: BigDecimal,
    pub currency: String,
    pub purchase_date: Option<NaiveDate>,
    pub purchase_price: Option<BigDecimal>,
    pub depreciation_rate: Option<BigDecimal>,
    pub last_valuation_date: Option<NaiveDate>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = user_assets)]
pub struct NewUserAsset {
    pub user_id: i64,
    pub asset_type: String,
    pub name: String,
    pub description: Option<String>,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub estimated_value: BigDecimal,
    pub currency: String,
    pub purchase_date: Option<NaiveDate>,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub purchase_price: Option<BigDecimal>,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub depreciation_rate: Option<BigDecimal>,
}

// ============================================================================
// User Liabilities
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = user_liabilities)]
pub struct UserLiability {
    pub id: i64,
    pub user_id: i64,
    pub liability_type: String,
    pub name: String,
    pub description: Option<String>,
    pub amount: BigDecimal,
    pub currency: String,
    pub due_date: Option<NaiveDate>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = user_liabilities)]
pub struct NewUserLiability {
    pub user_id: i64,
    pub liability_type: String,
    pub name: String,
    pub description: Option<String>,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub amount: BigDecimal,
    pub currency: String,
    pub due_date: Option<NaiveDate>,
}

// ============================================================================
// Net Worth Snapshots
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = net_worth_snapshots)]
pub struct NetWorthSnapshot {
    pub id: i64,
    pub user_id: i64,
    pub snapshot_date: NaiveDate,
    pub total_assets: BigDecimal,
    pub total_liabilities: BigDecimal,
    pub net_worth: BigDecimal,
    pub currency: String,
    pub breakdown: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = net_worth_snapshots)]
pub struct NewNetWorthSnapshot {
    pub user_id: i64,
    pub snapshot_date: NaiveDate,
    pub total_assets: BigDecimal,
    pub total_liabilities: BigDecimal,
    pub net_worth: BigDecimal,
    pub currency: String,
    pub breakdown: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct NetWorthResponse {
    pub current: NetWorthSummary,
    pub history: Vec<NetWorthHistoryPoint>,
}

#[derive(Debug, Serialize)]
pub struct NetWorthSummary {
    pub total_assets: String,
    pub total_liabilities: String,
    pub net_worth: String,
    pub currency: String,
    pub change_from_last_month: Option<String>,
    pub change_percentage: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct NetWorthHistoryPoint {
    pub date: NaiveDate,
    pub net_worth: String,
    pub total_assets: String,
    pub total_liabilities: String,
}

// ============================================================================
// Notifications
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = notification_preferences)]
pub struct NotificationPreference {
    pub id: i64,
    pub user_id: i64,
    pub notification_type: String,
    pub email_enabled: bool,
    pub push_enabled: bool,
    pub sms_enabled: bool,
    pub in_app_enabled: bool,
    pub threshold_value: Option<BigDecimal>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = notification_preferences)]
pub struct NewNotificationPreference {
    pub user_id: i64,
    pub notification_type: String,
    pub email_enabled: bool,
    pub push_enabled: bool,
    pub sms_enabled: bool,
    pub in_app_enabled: bool,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub threshold_value: Option<BigDecimal>,
}

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = notifications)]
pub struct Notification {
    pub id: i64,
    pub user_id: i64,
    pub notification_type: String,
    pub title: String,
    pub message: String,
    pub data: Option<serde_json::Value>,
    pub priority: String,
    pub is_read: bool,
    pub read_at: Option<DateTime<Utc>>,
    pub is_sent_email: bool,
    pub is_sent_push: bool,
    pub is_sent_sms: bool,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = notifications)]
pub struct NewNotification {
    pub user_id: i64,
    pub notification_type: String,
    pub title: String,
    pub message: String,
    pub data: Option<serde_json::Value>,
    pub priority: String,
    pub expires_at: Option<DateTime<Utc>>,
}

// ============================================================================
// Subscriptions
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = subscriptions)]
pub struct Subscription {
    pub id: i64,
    pub user_id: i64,
    pub account_id: Option<i64>,
    pub category_id: Option<i64>,
    pub name: String,
    pub provider: Option<String>,
    pub amount: BigDecimal,
    pub currency: String,
    pub billing_cycle: String,
    pub next_billing_date: NaiveDate,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub auto_renew: bool,
    pub website_url: Option<String>,
    pub login_email: Option<String>,
    pub notes: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = subscriptions)]
pub struct NewSubscription {
    pub user_id: i64,
    pub account_id: Option<i64>,
    pub category_id: Option<i64>,
    pub name: String,
    pub provider: Option<String>,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub amount: BigDecimal,
    pub currency: String,
    pub billing_cycle: String,
    pub next_billing_date: NaiveDate,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub auto_renew: bool,
    pub website_url: Option<String>,
    pub login_email: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SubscriptionResponse {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub provider: Option<String>,
    pub amount: String,
    pub currency: String,
    pub billing_cycle: String,
    pub monthly_cost: String,
    pub yearly_cost: String,
    pub next_billing_date: NaiveDate,
    pub days_until_billing: i64,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

// ============================================================================
// Investment Assets
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = investment_assets)]
pub struct InvestmentAsset {
    pub id: i64,
    pub user_id: i64,
    pub account_id: i64,
    pub asset_type: String,
    pub symbol: String,
    pub name: String,
    pub quantity: BigDecimal,
    pub average_cost_basis: BigDecimal,
    pub total_invested: BigDecimal,
    pub currency: String,
    pub sector: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = investment_assets)]
pub struct NewInvestmentAsset {
    pub user_id: i64,
    pub account_id: i64,
    pub asset_type: String,
    pub symbol: String,
    pub name: String,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub quantity: BigDecimal,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub average_cost_basis: BigDecimal,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub total_invested: BigDecimal,
    pub currency: String,
    pub sector: Option<String>,
    pub notes: Option<String>,
}

// ============================================================================
// Dividends
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = dividends)]
pub struct Dividend {
    pub id: i64,
    pub asset_id: i64,
    pub user_id: i64,
    pub amount: BigDecimal,
    pub currency: String,
    pub ex_dividend_date: Option<NaiveDate>,
    pub pay_date: NaiveDate,
    pub dividend_type: String,
    pub shares_held_at_record: Option<BigDecimal>,
    pub per_share_amount: Option<BigDecimal>,
    pub is_reinvested: bool,
    pub reinvested_transaction_id: Option<i64>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = dividends)]
pub struct NewDividend {
    pub asset_id: i64,
    pub user_id: i64,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub amount: BigDecimal,
    pub currency: String,
    pub ex_dividend_date: Option<NaiveDate>,
    pub pay_date: NaiveDate,
    pub dividend_type: String,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub shares_held_at_record: Option<BigDecimal>,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub per_share_amount: Option<BigDecimal>,
    pub is_reinvested: bool,
    pub reinvested_transaction_id: Option<i64>,
}

// ============================================================================
// Asset Allocation Targets
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = asset_allocation_targets)]
pub struct AssetAllocationTarget {
    pub id: i64,
    pub user_id: i64,
    pub asset_class: String,
    pub target_percentage: BigDecimal,
    pub tolerance_percentage: BigDecimal,
    pub priority: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = asset_allocation_targets)]
pub struct NewAssetAllocationTarget {
    pub user_id: i64,
    pub asset_class: String,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub target_percentage: BigDecimal,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub tolerance_percentage: BigDecimal,
    pub priority: i32,
}

// ============================================================================
// Financial Events (Calendar)
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = financial_events)]
pub struct FinancialEvent {
    pub id: i64,
    pub user_id: i64,
    pub event_type: String,
    pub title: String,
    pub description: Option<String>,
    pub event_date: NaiveDate,
    pub event_time: Option<NaiveTime>,
    pub amount: Option<BigDecimal>,
    pub currency: Option<String>,
    pub related_id: Option<i64>,
    pub related_type: Option<String>,
    pub is_recurring: bool,
    pub recurrence_rule: Option<String>,
    pub reminder_enabled: bool,
    pub reminder_minutes_before: i32,
    pub color: Option<String>,
    pub is_completed: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = financial_events)]
pub struct NewFinancialEvent {
    pub user_id: i64,
    pub event_type: String,
    pub title: String,
    pub description: Option<String>,
    pub event_date: NaiveDate,
    pub event_time: Option<NaiveTime>,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub amount: Option<BigDecimal>,
    pub currency: Option<String>,
    pub related_id: Option<i64>,
    pub related_type: Option<String>,
    pub is_recurring: bool,
    pub recurrence_rule: Option<String>,
    pub reminder_enabled: bool,
    pub reminder_minutes_before: i32,
    pub color: Option<String>,
}

// ============================================================================
// Tax Categories
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = tax_categories)]
pub struct TaxCategory {
    pub id: i64,
    pub user_id: Option<i64>,
    pub name: String,
    pub tax_form: Option<String>,
    pub line_number: Option<String>,
    pub is_deductible: bool,
    pub is_income: bool,
    pub description: Option<String>,
    pub is_system: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = tax_categories)]
pub struct NewTaxCategory {
    pub user_id: Option<i64>,
    pub name: String,
    pub tax_form: Option<String>,
    pub line_number: Option<String>,
    pub is_deductible: bool,
    pub is_income: bool,
    pub description: Option<String>,
    pub is_system: bool,
}

// ============================================================================
// Tax Deductions
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = tax_deductions)]
pub struct TaxDeduction {
    pub id: i64,
    pub user_id: i64,
    pub tax_year: i32,
    pub tax_category_id: i64,
    pub transaction_id: Option<i64>,
    pub amount: BigDecimal,
    pub description: Option<String>,
    pub receipt_document_id: Option<i64>,
    pub is_verified: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = tax_deductions)]
pub struct NewTaxDeduction {
    pub user_id: i64,
    pub tax_year: i32,
    pub tax_category_id: i64,
    pub transaction_id: Option<i64>,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub amount: BigDecimal,
    pub description: Option<String>,
    pub receipt_document_id: Option<i64>,
}

// ============================================================================
// Credit Scores
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = credit_scores)]
pub struct CreditScore {
    pub id: i64,
    pub user_id: i64,
    pub score: i32,
    pub score_provider: String,
    pub score_type: String,
    pub score_date: NaiveDate,
    pub factors: Option<serde_json::Value>,
    pub previous_score: Option<i32>,
    pub change_from_previous: Option<i32>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = credit_scores)]
pub struct NewCreditScore {
    pub user_id: i64,
    pub score: i32,
    pub score_provider: String,
    pub score_type: String,
    pub score_date: NaiveDate,
    pub factors: Option<serde_json::Value>,
    pub previous_score: Option<i32>,
    pub change_from_previous: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct CreditScoreResponse {
    pub id: i64,
    pub score: i32,
    pub score_provider: String,
    pub score_type: String,
    pub score_date: NaiveDate,
    pub score_rating: String, // "Excellent", "Good", "Fair", "Poor"
    pub factors: Option<serde_json::Value>,
    pub previous_score: Option<i32>,
    pub change_from_previous: Option<i32>,
    pub created_at: DateTime<Utc>,
}

// ============================================================================
// Insurance Policies
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = insurance_policies)]
pub struct InsurancePolicy {
    pub id: i64,
    pub user_id: i64,
    pub policy_type: String,
    pub provider_name: String,
    pub policy_number: Option<String>,
    pub premium_amount: BigDecimal,
    pub premium_frequency: String,
    pub coverage_amount: Option<BigDecimal>,
    pub deductible_amount: Option<BigDecimal>,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub next_payment_date: Option<NaiveDate>,
    pub auto_pay_enabled: bool,
    pub agent_name: Option<String>,
    pub agent_phone: Option<String>,
    pub agent_email: Option<String>,
    pub notes: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = insurance_policies)]
pub struct NewInsurancePolicy {
    pub user_id: i64,
    pub policy_type: String,
    pub provider_name: String,
    pub policy_number: Option<String>,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub premium_amount: BigDecimal,
    pub premium_frequency: String,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub coverage_amount: Option<BigDecimal>,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub deductible_amount: Option<BigDecimal>,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub next_payment_date: Option<NaiveDate>,
    pub auto_pay_enabled: bool,
    pub agent_name: Option<String>,
    pub agent_phone: Option<String>,
    pub agent_email: Option<String>,
    pub notes: Option<String>,
}

// ============================================================================
// Insurance Claims
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = insurance_claims)]
pub struct InsuranceClaim {
    pub id: i64,
    pub policy_id: i64,
    pub claim_number: Option<String>,
    pub claim_date: NaiveDate,
    pub incident_date: Option<NaiveDate>,
    pub description: Option<String>,
    pub amount_claimed: BigDecimal,
    pub amount_approved: Option<BigDecimal>,
    pub amount_paid: Option<BigDecimal>,
    pub status: String,
    pub adjuster_name: Option<String>,
    pub adjuster_phone: Option<String>,
    pub adjuster_email: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = insurance_claims)]
pub struct NewInsuranceClaim {
    pub policy_id: i64,
    pub claim_number: Option<String>,
    pub claim_date: NaiveDate,
    pub incident_date: Option<NaiveDate>,
    pub description: Option<String>,
    #[serde(deserialize_with = "deserialize_bigdecimal")]
    pub amount_claimed: BigDecimal,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub amount_approved: Option<BigDecimal>,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub amount_paid: Option<BigDecimal>,
    pub status: String,
    pub adjuster_name: Option<String>,
    pub adjuster_phone: Option<String>,
    pub adjuster_email: Option<String>,
    pub notes: Option<String>,
}

// ============================================================================
// Documents
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = documents)]
pub struct Document {
    pub id: i64,
    pub user_id: i64,
    pub document_type: String,
    pub name: String,
    pub description: Option<String>,
    pub file_path: String,
    pub file_size: i64,
    pub mime_type: String,
    pub checksum: Option<String>,
    pub transaction_id: Option<i64>,
    pub tax_year: Option<i32>,
    pub tags: Option<Vec<Option<String>>>,
    pub is_archived: bool,
    pub s3_bucket: Option<String>,
    pub s3_region: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = documents)]
pub struct NewDocument {
    pub user_id: i64,
    pub document_type: String,
    pub name: String,
    pub description: Option<String>,
    pub file_path: String,
    pub file_size: i64,
    pub mime_type: String,
    pub checksum: Option<String>,
    pub transaction_id: Option<i64>,
    pub tax_year: Option<i32>,
    pub tags: Option<Vec<Option<String>>>,
    pub s3_bucket: Option<String>,
    pub s3_region: Option<String>,
}

// ============================================================================
// Exchange Rates
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = exchange_rates)]
pub struct ExchangeRate {
    pub id: i64,
    pub base_currency: String,
    pub target_currency: String,
    pub rate: BigDecimal,
    pub rate_date: NaiveDate,
    pub source: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = exchange_rates)]
pub struct NewExchangeRate {
    pub base_currency: String,
    pub target_currency: String,
    pub rate: BigDecimal,
    pub rate_date: NaiveDate,
    pub source: String,
}

// ============================================================================
// Income Sources
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = income_sources)]
pub struct IncomeSource {
    pub id: i64,
    pub user_id: i64,
    pub account_id: Option<i64>,
    pub name: String,
    pub income_type: String,
    pub expected_amount: Option<BigDecimal>,
    pub currency: String,
    pub frequency: Option<String>,
    pub next_payment_date: Option<NaiveDate>,
    pub is_taxable: bool,
    pub tax_withholding_rate: Option<BigDecimal>,
    pub employer_name: Option<String>,
    pub is_active: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = income_sources)]
pub struct NewIncomeSource {
    pub user_id: i64,
    pub account_id: Option<i64>,
    pub name: String,
    pub income_type: String,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub expected_amount: Option<BigDecimal>,
    pub currency: String,
    pub frequency: Option<String>,
    pub next_payment_date: Option<NaiveDate>,
    pub is_taxable: bool,
    #[serde(default, deserialize_with = "deserialize_bigdecimal_option")]
    pub tax_withholding_rate: Option<BigDecimal>,
    pub employer_name: Option<String>,
    pub notes: Option<String>,
}

// ============================================================================
// Financial Health Scores
// ============================================================================

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = financial_health_scores)]
pub struct FinancialHealthScore {
    pub id: i64,
    pub user_id: i64,
    pub score: i32,
    pub score_date: NaiveDate,
    pub components: serde_json::Value,
    pub strengths: Option<Vec<Option<String>>>,
    pub weaknesses: Option<Vec<Option<String>>>,
    pub recommendations: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = financial_health_scores)]
pub struct NewFinancialHealthScore {
    pub user_id: i64,
    pub score: i32,
    pub score_date: NaiveDate,
    pub components: serde_json::Value,
    pub strengths: Option<Vec<Option<String>>>,
    pub weaknesses: Option<Vec<Option<String>>>,
    pub recommendations: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct FinancialHealthResponse {
    pub id: i64,
    pub score: i32,
    pub score_date: NaiveDate,
    pub score_rating: String, // "Excellent", "Good", "Fair", "Poor"
    pub components: serde_json::Value,
    pub strengths: Vec<String>,
    pub weaknesses: Vec<String>,
    pub recommendations: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}
