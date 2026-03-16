use wasm_bindgen::prelude::*;
use serde::Serialize;
use sha2::{Digest, Sha256};
use web_sys::console;

/// Initialize the WASM module
#[wasm_bindgen(start)]
pub fn main() {
    // Module initialized
    console::log_1(&JsValue::from_str("WASM crypto module loaded"));
}

/// Log a message to the browser console
#[wasm_bindgen]
pub fn log(message: &str) {
    console::log_1(&JsValue::from_str(message));
}

/// Validate password strength
/// Returns a score from 0-100 and a list of suggestions
#[wasm_bindgen]
pub fn validate_password_strength(password: &str) -> JsValue {
    #[derive(Serialize)]
    struct PasswordScore {
        score: u8,
        strength: String,
        suggestions: Vec<String>,
    }

    let mut score = 0u8;
    let mut suggestions = Vec::new();

    // Length check
    let len = password.len();
    if len >= 8 {
        score += 20;
    } else {
        suggestions.push("Password should be at least 8 characters long".to_string());
    }

    if len >= 12 {
        score += 10;
    }

    if len >= 16 {
        score += 10;
    }

    // Uppercase check
    if password.chars().any(|c| c.is_uppercase()) {
        score += 15;
    } else {
        suggestions.push("Add uppercase letters".to_string());
    }

    // Lowercase check
    if password.chars().any(|c| c.is_lowercase()) {
        score += 15;
    } else {
        suggestions.push("Add lowercase letters".to_string());
    }

    // Number check
    if password.chars().any(|c| c.is_numeric()) {
        score += 15;
    } else {
        suggestions.push("Add numbers".to_string());
    }

    // Special character check
    if password.chars().any(|c| !c.is_alphanumeric()) {
        score += 15;
    } else {
        suggestions.push("Add special characters".to_string());
    }

    let strength = match score {
        0..=30 => "Weak",
        31..=60 => "Medium",
        61..=80 => "Strong",
        _ => "Very Strong",
    };

    let result = PasswordScore {
        score,
        strength: strength.to_string(),
        suggestions,
    };

    serde_wasm_bindgen::to_value(&result).unwrap()
}

/// Hash a string using SHA256
#[wasm_bindgen]
pub fn sha256_hash(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let result = hasher.finalize();
    hex::encode(result)
}

/// Validate account number format
/// Returns true if valid, false otherwise
#[wasm_bindgen]
pub fn validate_account_number(account_number: &str) -> bool {
    // Account number should be 10-16 digits
    if account_number.len() < 10 || account_number.len() > 16 {
        return false;
    }

    // All characters should be digits
    account_number.chars().all(|c| c.is_numeric())
}

/// Calculate checksum for transaction validation
#[wasm_bindgen]
pub fn calculate_transaction_checksum(amount: f64, account_from: &str, account_to: &str) -> String {
    let data = format!("{}{}{}", amount, account_from, account_to);
    sha256_hash(&data)
}

/// Validate email format (client-side)
#[wasm_bindgen]
pub fn validate_email(email: &str) -> bool {
    // Simple email validation
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        return false;
    }

    let local = parts[0];
    let domain = parts[1];

    // Basic checks
    !local.is_empty()
        && !domain.is_empty()
        && domain.contains('.')
        && !email.starts_with('@')
        && !email.ends_with('@')
}

/// Format currency amount
#[wasm_bindgen]
pub fn format_currency(amount: f64, currency: &str) -> String {
    format!("{} {:.2}", currency, amount)
}

/// Validate IBAN (International Bank Account Number)
#[wasm_bindgen]
pub fn validate_iban(iban: &str) -> bool {
    let iban = iban.replace(' ', "").to_uppercase();

    // IBAN should be between 15 and 34 characters
    if iban.len() < 15 || iban.len() > 34 {
        return false;
    }

    // First two characters should be letters (country code)
    let country_code = &iban[0..2];
    if !country_code.chars().all(|c| c.is_alphabetic()) {
        return false;
    }

    // Next two should be check digits
    let check_digits = &iban[2..4];
    if !check_digits.chars().all(|c| c.is_numeric()) {
        return false;
    }

    true // Simplified validation
}

/// Generate a random transaction ID
#[wasm_bindgen]
pub fn generate_transaction_id() -> String {
    use getrandom::getrandom;

    let mut buf = [0u8; 16];
    getrandom(&mut buf).unwrap();

    format!("TXN-{}", hex::encode(buf))
}

/// Calculate interest for a given principal, rate, and time
#[wasm_bindgen]
pub fn calculate_simple_interest(principal: f64, rate: f64, time: f64) -> f64 {
    (principal * rate * time) / 100.0
}

/// Calculate compound interest
#[wasm_bindgen]
pub fn calculate_compound_interest(principal: f64, rate: f64, time: f64, frequency: u32) -> f64 {
    let n = frequency as f64;
    let r = rate / 100.0;
    let amount = principal * (1.0 + r / n).powf(n * time);
    amount - principal
}

/// Encode data to base64
#[wasm_bindgen]
pub fn encode_base64(data: &str) -> String {
    base64::Engine::encode(&base64::engine::general_purpose::STANDARD, data.as_bytes())
}

/// Decode base64 data
#[wasm_bindgen]
pub fn decode_base64(encoded: &str) -> Result<String, JsValue> {
    match base64::Engine::decode(&base64::engine::general_purpose::STANDARD, encoded) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(s) => Ok(s),
            Err(e) => Err(JsValue::from_str(&format!("UTF-8 decode error: {}", e))),
        },
        Err(e) => Err(JsValue::from_str(&format!("Base64 decode error: {}", e))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_account_number() {
        assert!(validate_account_number("1234567890"));
        assert!(validate_account_number("12345678901234"));
        assert!(!validate_account_number("123")); // Too short
        assert!(!validate_account_number("abcd1234567890")); // Contains letters
    }

    #[test]
    fn test_validate_email() {
        assert!(validate_email("user@example.com"));
        assert!(!validate_email("invalid-email"));
        assert!(!validate_email("@example.com"));
    }

    #[test]
    fn test_calculate_simple_interest() {
        let interest = calculate_simple_interest(1000.0, 5.0, 2.0);
        assert_eq!(interest, 100.0);
    }

    #[test]
    fn test_sha256_hash() {
        let hash = sha256_hash("hello");
        assert_eq!(hash.len(), 64); // SHA256 produces 64 hex characters
    }
}
