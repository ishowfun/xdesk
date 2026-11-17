use anyhow::Result;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use chrono::{Duration, Utc};
use crate::config::AuthConfig;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64,  // user_id
    pub exp: i64,  // expiration time
    pub iat: i64,  // issued at
}

pub fn generate_jwt(user_id: i64, config: &AuthConfig) -> Result<String> {
    let now = Utc::now();
    let exp = now + Duration::hours(config.jwt_expire_hours as i64);

    let claims = Claims {
        sub: user_id,
        exp: exp.timestamp(),
        iat: now.timestamp(),
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )?;

    Ok(token)
}

pub fn verify_jwt(token: &str, secret: &str) -> Result<Claims> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;

    Ok(token_data.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jwt_roundtrip() {
        let config = AuthConfig {
            jwt_secret: "test_secret".to_string(),
            jwt_expire_hours: 24,
            device_id_length: 9,
        };

        let user_id = 123;
        let token = generate_jwt(user_id, &config).unwrap();
        let claims = verify_jwt(&token, &config.jwt_secret).unwrap();

        assert_eq!(claims.sub, user_id);
    }
}
