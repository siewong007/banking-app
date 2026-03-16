// @generated automatically by Diesel CLI.

diesel::table! {
    accounts (id) {
        id -> Int8,
        user_id -> Int8,
        account_number -> Varchar,
        account_type -> Varchar,
        currency -> Varchar,
        balance -> Numeric,
        is_active -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    asset_allocation_targets (id) {
        id -> Int8,
        user_id -> Int8,
        asset_class -> Varchar,
        target_percentage -> Numeric,
        tolerance_percentage -> Numeric,
        priority -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    bill_payments (id) {
        id -> Int8,
        bill_id -> Int8,
        transaction_id -> Nullable<Int8>,
        due_date -> Date,
        paid_date -> Nullable<Date>,
        amount_due -> Numeric,
        amount_paid -> Nullable<Numeric>,
        status -> Varchar,
        payment_method -> Nullable<Varchar>,
        confirmation_number -> Nullable<Varchar>,
        notes -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    bills (id) {
        id -> Int8,
        user_id -> Int8,
        account_id -> Nullable<Int8>,
        payee_name -> Varchar,
        category_id -> Nullable<Int8>,
        amount -> Numeric,
        currency -> Varchar,
        due_day_of_month -> Nullable<Int4>,
        frequency -> Varchar,
        next_due_date -> Date,
        reminder_days_before -> Int4,
        auto_pay_enabled -> Bool,
        auto_pay_account_id -> Nullable<Int8>,
        website_url -> Nullable<Varchar>,
        notes -> Nullable<Text>,
        is_active -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    budget_periods (id) {
        id -> Int8,
        budget_id -> Int8,
        period_start -> Date,
        period_end -> Date,
        budgeted_amount -> Numeric,
        actual_amount -> Numeric,
        rollover_amount -> Numeric,
        status -> Varchar,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    budgets (id) {
        id -> Int8,
        user_id -> Int8,
        category_id -> Nullable<Int8>,
        name -> Varchar,
        amount -> Numeric,
        currency -> Varchar,
        cycle_type -> Varchar,
        start_date -> Date,
        end_date -> Nullable<Date>,
        rollover_unused -> Bool,
        alert_threshold -> Numeric,
        is_active -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    credit_scores (id) {
        id -> Int8,
        user_id -> Int8,
        score -> Int4,
        score_provider -> Varchar,
        score_type -> Varchar,
        score_date -> Date,
        factors -> Nullable<Jsonb>,
        previous_score -> Nullable<Int4>,
        change_from_previous -> Nullable<Int4>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    debt_payments (id) {
        id -> Int8,
        debt_id -> Int8,
        transaction_id -> Nullable<Int8>,
        payment_date -> Date,
        amount -> Numeric,
        principal_paid -> Numeric,
        interest_paid -> Numeric,
        fees_paid -> Numeric,
        balance_after -> Numeric,
        payment_type -> Varchar,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    debts (id) {
        id -> Int8,
        user_id -> Int8,
        account_id -> Nullable<Int8>,
        debt_type -> Varchar,
        creditor_name -> Varchar,
        original_amount -> Numeric,
        current_balance -> Numeric,
        currency -> Varchar,
        interest_rate -> Numeric,
        minimum_payment -> Numeric,
        payment_due_day -> Nullable<Int4>,
        start_date -> Date,
        expected_payoff_date -> Nullable<Date>,
        is_active -> Bool,
        notes -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    dividends (id) {
        id -> Int8,
        asset_id -> Int8,
        user_id -> Int8,
        amount -> Numeric,
        currency -> Varchar,
        ex_dividend_date -> Nullable<Date>,
        pay_date -> Date,
        dividend_type -> Varchar,
        shares_held_at_record -> Nullable<Numeric>,
        per_share_amount -> Nullable<Numeric>,
        is_reinvested -> Bool,
        reinvested_transaction_id -> Nullable<Int8>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    documents (id) {
        id -> Int8,
        user_id -> Int8,
        document_type -> Varchar,
        name -> Varchar,
        description -> Nullable<Text>,
        file_path -> Varchar,
        file_size -> Int8,
        mime_type -> Varchar,
        checksum -> Nullable<Varchar>,
        transaction_id -> Nullable<Int8>,
        tax_year -> Nullable<Int4>,
        tags -> Nullable<Array<Nullable<Text>>>,
        is_archived -> Bool,
        s3_bucket -> Nullable<Varchar>,
        s3_region -> Nullable<Varchar>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    exchange_rates (id) {
        id -> Int8,
        base_currency -> Varchar,
        target_currency -> Varchar,
        rate -> Numeric,
        rate_date -> Date,
        source -> Varchar,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    expense_categories (id) {
        id -> Int8,
        user_id -> Nullable<Int8>,
        name -> Varchar,
        parent_category_id -> Nullable<Int8>,
        icon -> Nullable<Varchar>,
        color -> Nullable<Varchar>,
        is_system -> Bool,
        is_income -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    financial_events (id) {
        id -> Int8,
        user_id -> Int8,
        event_type -> Varchar,
        title -> Varchar,
        description -> Nullable<Text>,
        event_date -> Date,
        event_time -> Nullable<Time>,
        amount -> Nullable<Numeric>,
        currency -> Nullable<Varchar>,
        related_id -> Nullable<Int8>,
        related_type -> Nullable<Varchar>,
        is_recurring -> Bool,
        recurrence_rule -> Nullable<Varchar>,
        reminder_enabled -> Bool,
        reminder_minutes_before -> Int4,
        color -> Nullable<Varchar>,
        is_completed -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    financial_goals (id) {
        id -> Int8,
        user_id -> Int8,
        account_id -> Nullable<Int8>,
        name -> Varchar,
        description -> Nullable<Text>,
        goal_type -> Varchar,
        target_amount -> Numeric,
        current_amount -> Numeric,
        currency -> Varchar,
        target_date -> Nullable<Date>,
        icon -> Nullable<Varchar>,
        color -> Nullable<Varchar>,
        priority -> Int4,
        status -> Varchar,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    financial_health_scores (id) {
        id -> Int8,
        user_id -> Int8,
        score -> Int4,
        score_date -> Date,
        components -> Jsonb,
        strengths -> Nullable<Array<Nullable<Text>>>,
        weaknesses -> Nullable<Array<Nullable<Text>>>,
        recommendations -> Nullable<Jsonb>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    goal_contributions (id) {
        id -> Int8,
        goal_id -> Int8,
        transaction_id -> Nullable<Int8>,
        savings_rule_id -> Nullable<Int8>,
        amount -> Numeric,
        contribution_type -> Varchar,
        notes -> Nullable<Text>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    goal_milestones (id) {
        id -> Int8,
        goal_id -> Int8,
        name -> Varchar,
        target_amount -> Numeric,
        target_percentage -> Nullable<Numeric>,
        target_date -> Nullable<Date>,
        achieved_date -> Nullable<Date>,
        is_achieved -> Bool,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    income_sources (id) {
        id -> Int8,
        user_id -> Int8,
        account_id -> Nullable<Int8>,
        name -> Varchar,
        income_type -> Varchar,
        expected_amount -> Nullable<Numeric>,
        currency -> Varchar,
        frequency -> Nullable<Varchar>,
        next_payment_date -> Nullable<Date>,
        is_taxable -> Bool,
        tax_withholding_rate -> Nullable<Numeric>,
        employer_name -> Nullable<Varchar>,
        is_active -> Bool,
        notes -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    insurance_claims (id) {
        id -> Int8,
        policy_id -> Int8,
        claim_number -> Nullable<Varchar>,
        claim_date -> Date,
        incident_date -> Nullable<Date>,
        description -> Nullable<Text>,
        amount_claimed -> Numeric,
        amount_approved -> Nullable<Numeric>,
        amount_paid -> Nullable<Numeric>,
        status -> Varchar,
        adjuster_name -> Nullable<Varchar>,
        adjuster_phone -> Nullable<Varchar>,
        adjuster_email -> Nullable<Varchar>,
        notes -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    insurance_policies (id) {
        id -> Int8,
        user_id -> Int8,
        policy_type -> Varchar,
        provider_name -> Varchar,
        policy_number -> Nullable<Varchar>,
        premium_amount -> Numeric,
        premium_frequency -> Varchar,
        coverage_amount -> Nullable<Numeric>,
        deductible_amount -> Nullable<Numeric>,
        start_date -> Date,
        end_date -> Nullable<Date>,
        next_payment_date -> Nullable<Date>,
        auto_pay_enabled -> Bool,
        agent_name -> Nullable<Varchar>,
        agent_phone -> Nullable<Varchar>,
        agent_email -> Nullable<Varchar>,
        notes -> Nullable<Text>,
        is_active -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    investment_assets (id) {
        id -> Int8,
        user_id -> Int8,
        account_id -> Int8,
        asset_type -> Varchar,
        symbol -> Varchar,
        name -> Varchar,
        quantity -> Numeric,
        average_cost_basis -> Numeric,
        total_invested -> Numeric,
        currency -> Varchar,
        sector -> Nullable<Varchar>,
        notes -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    merchant_mappings (id) {
        id -> Int8,
        user_id -> Nullable<Int8>,
        merchant_name -> Varchar,
        merchant_pattern -> Nullable<Varchar>,
        category_id -> Int8,
        is_global -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    notification_preferences (id) {
        id -> Int8,
        user_id -> Int8,
        notification_type -> Varchar,
        email_enabled -> Bool,
        push_enabled -> Bool,
        sms_enabled -> Bool,
        in_app_enabled -> Bool,
        threshold_value -> Nullable<Numeric>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    notifications (id) {
        id -> Int8,
        user_id -> Int8,
        notification_type -> Varchar,
        title -> Varchar,
        message -> Text,
        data -> Nullable<Jsonb>,
        priority -> Varchar,
        is_read -> Bool,
        read_at -> Nullable<Timestamptz>,
        is_sent_email -> Bool,
        is_sent_push -> Bool,
        is_sent_sms -> Bool,
        created_at -> Timestamptz,
        expires_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    passkeys (id) {
        id -> Int8,
        user_id -> Int8,
        credential_id -> Text,
        public_key -> Text,
        counter -> Int8,
        credential_type -> Text,
        user_handle -> Nullable<Text>,
        name -> Text,
        created_at -> Nullable<Timestamptz>,
        last_used_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    permissions (id) {
        id -> Int8,
        name -> Varchar,
        resource -> Varchar,
        action -> Varchar,
        description -> Nullable<Text>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    recurring_transactions (id) {
        id -> Int8,
        user_id -> Int8,
        from_account_id -> Nullable<Int8>,
        to_account_id -> Nullable<Int8>,
        amount -> Numeric,
        currency -> Varchar,
        transaction_type -> Varchar,
        description -> Nullable<Text>,
        category_id -> Nullable<Int8>,
        frequency -> Varchar,
        next_occurrence -> Date,
        end_date -> Nullable<Date>,
        occurrences_remaining -> Nullable<Int4>,
        is_active -> Bool,
        last_executed -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    refresh_tokens (id) {
        id -> Int8,
        user_id -> Int8,
        token_hash -> Text,
        family_id -> Text,
        expires_at -> Timestamptz,
        created_at -> Timestamptz,
        last_used_at -> Nullable<Timestamptz>,
        is_revoked -> Bool,
    }
}

diesel::table! {
    role_permissions (role_id, permission_id) {
        role_id -> Int8,
        permission_id -> Int8,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    roles (id) {
        id -> Int8,
        name -> Varchar,
        description -> Nullable<Text>,
        is_system_role -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    savings_rules (id) {
        id -> Int8,
        user_id -> Int8,
        goal_id -> Nullable<Int8>,
        source_account_id -> Int8,
        destination_account_id -> Int8,
        rule_type -> Varchar,
        amount -> Nullable<Numeric>,
        percentage -> Nullable<Numeric>,
        round_up_to -> Numeric,
        max_per_transaction -> Nullable<Numeric>,
        max_per_month -> Nullable<Numeric>,
        is_active -> Bool,
        total_saved -> Numeric,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    stock_holdings (id) {
        id -> Int8,
        user_id -> Int8,
        account_id -> Int8,
        symbol -> Varchar,
        company_name -> Varchar,
        quantity -> Numeric,
        average_purchase_price -> Numeric,
        total_invested -> Numeric,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    stock_transactions (id) {
        id -> Int8,
        user_id -> Int8,
        account_id -> Int8,
        holding_id -> Nullable<Int8>,
        transaction_type -> Varchar,
        symbol -> Varchar,
        company_name -> Varchar,
        quantity -> Numeric,
        price_per_share -> Numeric,
        total_amount -> Numeric,
        fees -> Numeric,
        status -> Varchar,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    subscriptions (id) {
        id -> Int8,
        user_id -> Int8,
        account_id -> Nullable<Int8>,
        category_id -> Nullable<Int8>,
        name -> Varchar,
        provider -> Nullable<Varchar>,
        amount -> Numeric,
        currency -> Varchar,
        billing_cycle -> Varchar,
        next_billing_date -> Date,
        start_date -> Date,
        end_date -> Nullable<Date>,
        auto_renew -> Bool,
        website_url -> Nullable<Varchar>,
        login_email -> Nullable<Varchar>,
        notes -> Nullable<Text>,
        is_active -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    tax_categories (id) {
        id -> Int8,
        user_id -> Nullable<Int8>,
        name -> Varchar,
        tax_form -> Nullable<Varchar>,
        line_number -> Nullable<Varchar>,
        is_deductible -> Bool,
        is_income -> Bool,
        description -> Nullable<Text>,
        is_system -> Bool,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    tax_deductions (id) {
        id -> Int8,
        user_id -> Int8,
        tax_year -> Int4,
        tax_category_id -> Int8,
        transaction_id -> Nullable<Int8>,
        amount -> Numeric,
        description -> Nullable<Text>,
        receipt_document_id -> Nullable<Int8>,
        is_verified -> Bool,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    transaction_categories (id) {
        id -> Int8,
        transaction_id -> Int8,
        category_id -> Int8,
        amount -> Numeric,
        is_auto_categorized -> Bool,
        confidence_score -> Nullable<Numeric>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    transactions (id) {
        id -> Int8,
        from_account_id -> Nullable<Int8>,
        to_account_id -> Nullable<Int8>,
        amount -> Numeric,
        currency -> Varchar,
        transaction_type -> Varchar,
        description -> Nullable<Text>,
        status -> Varchar,
        reference_number -> Nullable<Varchar>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    user_assets (id) {
        id -> Int8,
        user_id -> Int8,
        asset_type -> Varchar,
        name -> Varchar,
        description -> Nullable<Text>,
        estimated_value -> Numeric,
        currency -> Varchar,
        purchase_date -> Nullable<Date>,
        purchase_price -> Nullable<Numeric>,
        depreciation_rate -> Nullable<Numeric>,
        last_valuation_date -> Nullable<Date>,
        is_active -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    user_liabilities (id) {
        id -> Int8,
        user_id -> Int8,
        liability_type -> Varchar,
        name -> Varchar,
        description -> Nullable<Text>,
        amount -> Numeric,
        currency -> Varchar,
        due_date -> Nullable<Date>,
        is_active -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    user_roles (user_id, role_id) {
        user_id -> Int8,
        role_id -> Int8,
        assigned_at -> Timestamptz,
        assigned_by -> Nullable<Int8>,
    }
}

diesel::table! {
    users (id) {
        id -> Int8,
        email -> Varchar,
        password_hash -> Varchar,
        first_name -> Varchar,
        last_name -> Varchar,
        phone -> Nullable<Varchar>,
        date_of_birth -> Nullable<Date>,
        address -> Nullable<Text>,
        is_active -> Bool,
        is_verified -> Bool,
        role -> Varchar,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    net_worth_snapshots (id) {
        id -> Int8,
        user_id -> Int8,
        snapshot_date -> Date,
        total_assets -> Numeric,
        total_liabilities -> Numeric,
        net_worth -> Numeric,
        currency -> Varchar,
        breakdown -> Nullable<Jsonb>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    webauthn_challenges (id) {
        id -> Int8,
        challenge_id -> Text,
        user_id -> Int8,
        challenge_type -> Text,
        challenge_data -> Text,
        created_at -> Nullable<Timestamptz>,
        expires_at -> Timestamptz,
    }
}

// Define relationships
diesel::joinable!(accounts -> users (user_id));
diesel::joinable!(asset_allocation_targets -> users (user_id));
diesel::joinable!(bill_payments -> bills (bill_id));
diesel::joinable!(bills -> users (user_id));
diesel::joinable!(budget_periods -> budgets (budget_id));
diesel::joinable!(budgets -> users (user_id));
diesel::joinable!(budgets -> expense_categories (category_id));
diesel::joinable!(credit_scores -> users (user_id));
diesel::joinable!(debt_payments -> debts (debt_id));
diesel::joinable!(debts -> users (user_id));
diesel::joinable!(dividends -> investment_assets (asset_id));
diesel::joinable!(dividends -> users (user_id));
diesel::joinable!(documents -> users (user_id));
diesel::joinable!(financial_events -> users (user_id));
diesel::joinable!(financial_goals -> users (user_id));
diesel::joinable!(financial_health_scores -> users (user_id));
diesel::joinable!(goal_contributions -> financial_goals (goal_id));
diesel::joinable!(goal_milestones -> financial_goals (goal_id));
diesel::joinable!(income_sources -> users (user_id));
diesel::joinable!(insurance_claims -> insurance_policies (policy_id));
diesel::joinable!(insurance_policies -> users (user_id));
diesel::joinable!(investment_assets -> users (user_id));
diesel::joinable!(investment_assets -> accounts (account_id));
diesel::joinable!(merchant_mappings -> expense_categories (category_id));
diesel::joinable!(net_worth_snapshots -> users (user_id));
diesel::joinable!(notification_preferences -> users (user_id));
diesel::joinable!(notifications -> users (user_id));
diesel::joinable!(passkeys -> users (user_id));
diesel::joinable!(recurring_transactions -> users (user_id));
diesel::joinable!(refresh_tokens -> users (user_id));
diesel::joinable!(role_permissions -> permissions (permission_id));
diesel::joinable!(role_permissions -> roles (role_id));
diesel::joinable!(savings_rules -> users (user_id));
diesel::joinable!(savings_rules -> financial_goals (goal_id));
diesel::joinable!(stock_holdings -> accounts (account_id));
diesel::joinable!(stock_holdings -> users (user_id));
diesel::joinable!(stock_transactions -> accounts (account_id));
diesel::joinable!(stock_transactions -> stock_holdings (holding_id));
diesel::joinable!(stock_transactions -> users (user_id));
diesel::joinable!(subscriptions -> users (user_id));
diesel::joinable!(tax_categories -> users (user_id));
diesel::joinable!(tax_deductions -> users (user_id));
diesel::joinable!(tax_deductions -> tax_categories (tax_category_id));
diesel::joinable!(transaction_categories -> transactions (transaction_id));
diesel::joinable!(transaction_categories -> expense_categories (category_id));
diesel::joinable!(user_assets -> users (user_id));
diesel::joinable!(user_liabilities -> users (user_id));
diesel::joinable!(user_roles -> roles (role_id));
diesel::joinable!(webauthn_challenges -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(
    accounts,
    asset_allocation_targets,
    bill_payments,
    bills,
    budget_periods,
    budgets,
    credit_scores,
    debt_payments,
    debts,
    dividends,
    documents,
    exchange_rates,
    expense_categories,
    financial_events,
    financial_goals,
    financial_health_scores,
    goal_contributions,
    goal_milestones,
    income_sources,
    insurance_claims,
    insurance_policies,
    investment_assets,
    merchant_mappings,
    net_worth_snapshots,
    notification_preferences,
    notifications,
    passkeys,
    permissions,
    recurring_transactions,
    refresh_tokens,
    role_permissions,
    roles,
    savings_rules,
    stock_holdings,
    stock_transactions,
    subscriptions,
    tax_categories,
    tax_deductions,
    transaction_categories,
    transactions,
    user_assets,
    user_liabilities,
    user_roles,
    users,
    webauthn_challenges,
);
