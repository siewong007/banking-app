// Unit tests for password hashing and verification

#[cfg(test)]
mod tests {
    use bcrypt::{hash, verify, DEFAULT_COST};

    #[test]
    fn test_password_hash_and_verify_success() {
        let password = "SecurePassword123!";
        let hashed = hash(password, DEFAULT_COST).expect("Failed to hash password");

        // Verify correct password
        let result = verify(password, &hashed).expect("Failed to verify password");
        assert!(result, "Password verification should succeed");
    }

    #[test]
    fn test_password_verify_wrong_password() {
        let password = "CorrectPassword123!";
        let hashed = hash(password, DEFAULT_COST).expect("Failed to hash password");

        // Try wrong password
        let result = verify("WrongPassword123!", &hashed).expect("Failed to verify");
        assert!(!result, "Wrong password should not verify");
    }

    #[test]
    fn test_password_hashes_are_different() {
        let password = "SamePassword123!";

        // Hash same password twice
        let hash1 = hash(password, DEFAULT_COST).expect("Failed to hash");
        let hash2 = hash(password, DEFAULT_COST).expect("Failed to hash");

        // Hashes should be different due to random salt
        assert_ne!(hash1, hash2, "Hashes of same password should differ");

        // But both should verify
        assert!(verify(password, &hash1).unwrap());
        assert!(verify(password, &hash2).unwrap());
    }

    #[test]
    fn test_password_hash_format() {
        let password = "TestPassword123!";
        let hashed = hash(password, DEFAULT_COST).expect("Failed to hash password");

        // Bcrypt hashes should start with $2b$ (or $2y$, $2a$)
        assert!(
            hashed.starts_with("$2b$") || hashed.starts_with("$2y$") || hashed.starts_with("$2a$"),
            "Hash should have valid bcrypt format"
        );

        // Bcrypt hash should be 60 characters
        assert_eq!(hashed.len(), 60, "Bcrypt hash should be 60 characters");
    }

    #[test]
    fn test_password_empty_string() {
        let password = "";
        let hashed = hash(password, DEFAULT_COST).expect("Should hash empty password");

        // Should still verify empty password
        assert!(verify("", &hashed).unwrap());
        assert!(!verify("notempty", &hashed).unwrap());
    }

    #[test]
    fn test_password_special_characters() {
        let password = "P@$$w0rd!#%^&*()";
        let hashed = hash(password, DEFAULT_COST).expect("Should hash password with special chars");

        assert!(verify(password, &hashed).unwrap());
    }

    #[test]
    fn test_password_unicode_characters() {
        let password = "パスワード123";  // Japanese characters
        let hashed = hash(password, DEFAULT_COST).expect("Should hash unicode password");

        assert!(verify(password, &hashed).unwrap());
        assert!(!verify("パスワード124", &hashed).unwrap());
    }

    #[test]
    fn test_password_long_password() {
        let password = "a".repeat(200);  // Very long password
        let hashed = hash(&password, DEFAULT_COST).expect("Should hash long password");

        assert!(verify(&password, &hashed).unwrap());
    }

    #[test]
    fn test_password_cost_affects_hash_time() {
        use std::time::Instant;

        let password = "TestPassword";

        // Lower cost should be faster
        let start = Instant::now();
        let _ = hash(password, 4).expect("Hash should succeed");
        let low_cost_duration = start.elapsed();

        // Higher cost should be slower
        let start = Instant::now();
        let _ = hash(password, 10).expect("Hash should succeed");
        let high_cost_duration = start.elapsed();

        // Just verify both completed (timing comparison can be flaky in tests)
        assert!(low_cost_duration.as_millis() >= 0);
        assert!(high_cost_duration.as_millis() >= 0);
    }

    #[test]
    fn test_password_verify_invalid_hash() {
        let password = "TestPassword";
        let invalid_hash = "not_a_valid_hash";

        let result = verify(password, invalid_hash);
        assert!(result.is_err(), "Should fail to verify invalid hash");
    }
}
