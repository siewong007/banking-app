// Unit tests for WebAuthn functionality
#[cfg(test)]
mod tests {
    use uuid::Uuid;
    use crate::models::passkey::NewPasskey;

    #[test]
    fn test_passkey_model_creation() {
        // Test that we can create a NewPasskey struct
        let user_id = Uuid::new_v4();
        let new_passkey = NewPasskey {
            user_id,
            credential_id: "test_cred_id".to_string(),
            public_key: r#"{"kty":"RSA","n":"test","e":"AQAB"}"#.to_string(),
            counter: 0,
            credential_type: "public-key".to_string(),
            user_handle: None,
            name: "Test Passkey".to_string(),
        };

        assert_eq!(new_passkey.user_id, user_id);
        assert_eq!(new_passkey.name, "Test Passkey");
        assert_eq!(new_passkey.counter, 0);
        assert_eq!(new_passkey.credential_type, "public-key");
    }

    #[test]
    fn test_webauthn_registration_request_creation() {
        use crate::services::webauthn_service::RegistrationFinishRequest;

        let user_id = Uuid::new_v4();
        let request = RegistrationFinishRequest {
            user_id,
            challenge: "test_challenge".to_string(),
            credential: serde_json::json!({"type": "public-key"}),
            name: "Test Passkey".to_string(),
        };

        assert_eq!(request.user_id, user_id);
        assert_eq!(request.challenge, "test_challenge");
        assert_eq!(request.name, "Test Passkey");
    }

    #[test]
    fn test_webauthn_basic_functionality() {
        // Test that we can create WebAuthn instances (basic smoke test)
        use webauthn_rs::WebauthnBuilder;
        use url::Url;

        let result = WebauthnBuilder::new("localhost", &Url::parse("http://localhost:8080").unwrap());
        assert!(result.is_ok(), "Failed to create WebAuthnBuilder");

        let builder = result.unwrap();
        let webauthn_result = builder.build();
        assert!(webauthn_result.is_ok(), "Failed to build WebAuthn instance");
    }
}
