use jsonwebtoken::{encode, Header, EncodingKey};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: Uuid,
    exp: usize,
    iat: usize,
}

fn main() {
    let expiration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize + 24 * 60 * 60;
    
    let user_id = Uuid::parse_str("7317d165-852c-4804-aed3-e4e57f709d89").unwrap();
    let claims = Claims {
        sub: user_id,
        exp: expiration,
        iat: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as usize,
    };
    
    let secret = "cfd651296d26717e4d47c17777a951e3";
    let token = encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_ref())).unwrap();
    println!("{}", token);
}
