// Library compatibility tests - ensuring all dependencies work correctly

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};
    use serde_json;
    use uuid::Uuid;
    use chrono::{Utc, Duration};

    // Test serde_json serialization/deserialization
    #[test]
    fn test_serde_json_serialization() {
        #[derive(Serialize, Deserialize, PartialEq, Debug)]
        struct TestData {
            name: String,
            value: i32,
        }

        let data = TestData {
            name: "test".to_string(),
            value: 42,
        };

        // Serialize
        let json = serde_json::to_string(&data).expect("Should serialize");
        assert!(json.contains("test"));
        assert!(json.contains("42"));

        // Deserialize
        let deserialized: TestData = serde_json::from_str(&json).expect("Should deserialize");
        assert_eq!(deserialized, data);
    }

    // Test UUID generation and parsing
    #[test]
    fn test_uuid_generation() {
        let uuid1 = Uuid::new_v4();
        let uuid2 = Uuid::new_v4();

        // UUIDs should be different
        assert_ne!(uuid1, uuid2);

        // UUID should be valid
        let uuid_str = uuid1.to_string();
        assert_eq!(uuid_str.len(), 36);  // Format: xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx

        // Should be able to parse UUID
        let parsed = Uuid::parse_str(&uuid_str).expect("Should parse UUID");
        assert_eq!(parsed, uuid1);
    }

    // Test chrono datetime operations
    #[test]
    fn test_chrono_datetime() {
        let now = Utc::now();
        let future = now + Duration::hours(1);
        let past = now - Duration::days(1);

        // Future should be after now
        assert!(future > now);

        // Past should be before now
        assert!(past < now);

        // Duration calculation
        let duration = future - now;
        assert_eq!(duration.num_hours(), 1);
    }

    // Test bigdecimal for financial calculations
    #[test]
    fn test_bigdecimal_precision() {
        use bigdecimal::{BigDecimal, FromPrimitive};
        use std::str::FromStr;

        // Create from string for precision
        let amount1 = BigDecimal::from_str("100.50").unwrap();
        let amount2 = BigDecimal::from_str("50.25").unwrap();

        // Addition
        let sum = &amount1 + &amount2;
        assert_eq!(sum.to_string(), "150.75");

        // Subtraction
        let diff = &amount1 - &amount2;
        assert_eq!(diff.to_string(), "50.25");

        // Multiplication
        let product = &amount1 * BigDecimal::from_i32(2).unwrap();
        assert_eq!(product.to_string(), "201.00");
    }

    // Test base64 encoding/decoding
    #[test]
    fn test_base64_encoding() {
        use base64::{engine::general_purpose, Engine as _};

        let data = b"Hello, World!";

        // Encode
        let encoded = general_purpose::STANDARD.encode(data);

        // Decode
        let decoded = general_purpose::STANDARD.decode(&encoded).expect("Should decode");

        assert_eq!(decoded, data);
    }

    // Test validator library
    #[test]
    fn test_validator_email() {
        use validator::Validate;

        #[derive(Debug, Validate)]
        struct TestEmail {
            #[validate(email)]
            email: String,
        }

        // Valid email
        let valid = TestEmail {
            email: "test@example.com".to_string(),
        };
        assert!(valid.validate().is_ok());

        // Invalid email
        let invalid = TestEmail {
            email: "not-an-email".to_string(),
        };
        assert!(invalid.validate().is_err());
    }

    // Test thiserror error types
    #[test]
    fn test_thiserror_error_creation() {
        use thiserror::Error;

        #[derive(Error, Debug)]
        enum TestError {
            #[error("Not found: {0}")]
            NotFound(String),
            #[error("Invalid data")]
            Invalid,
        }

        let error1 = TestError::NotFound("user".to_string());
        assert_eq!(error1.to_string(), "Not found: user");

        let error2 = TestError::Invalid;
        assert_eq!(error2.to_string(), "Invalid data");
    }

    // Test anyhow for error handling
    #[test]
    fn test_anyhow_error_handling() {
        use anyhow::{Result, bail, Context};

        fn might_fail(should_fail: bool) -> Result<String> {
            if should_fail {
                bail!("Operation failed");
            }
            Ok("Success".to_string())
        }

        fn with_context(should_fail: bool) -> Result<String> {
            might_fail(should_fail).context("Failed in with_context")
        }

        // Success case
        assert!(might_fail(false).is_ok());

        // Failure case
        assert!(might_fail(true).is_err());

        // With context
        let err = with_context(true).unwrap_err();
        let err_str = err.to_string();
        assert!(err_str.contains("Failed in with_context"));
    }
}

#[cfg(test)]
mod async_tests {
    use tokio;

    // Test tokio async runtime
    #[tokio::test]
    async fn test_tokio_async_runtime() {
        let result = async {
            tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
            "completed"
        }.await;

        assert_eq!(result, "completed");
    }

    // Test tokio::spawn
    #[tokio::test]
    async fn test_tokio_spawn() {
        let handle = tokio::spawn(async {
            42
        });

        let result = handle.await.expect("Task should complete");
        assert_eq!(result, 42);
    }

    // Test futures
    #[tokio::test]
    async fn test_futures_join() {
        use futures::future::join_all;

        let futures = vec![
            async { 1 },
            async { 2 },
            async { 3 },
        ];

        let results = join_all(futures).await;
        assert_eq!(results, vec![1, 2, 3]);
    }
}
