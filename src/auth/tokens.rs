use laravel::model::create;
use laravel::time::{Dates, ToSpan};
use sha2::{Digest, Sha256};

use crate::models::{ApiToken, User};

const TOKEN_PREFIX: &str = "al_";

pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token))
}

pub fn has_valid_format(token: &str) -> bool {
    token.starts_with(TOKEN_PREFIX) && token.len() == TOKEN_PREFIX.len() + 64
}

pub async fn issue(user: &User, name: &str, ttl_days: u32) -> laravel::Result<(ApiToken, String)> {
    let plaintext = format!("{TOKEN_PREFIX}{}", laravel::str::random(64));
    let expires_at = laravel::now().plus(i64::from(ttl_days).days()).timestamp();

    let token = create!(ApiToken {
        user_id: user.id,
        name,
        token_hash: hash_token(&plaintext),
        expires_at: Some(expires_at),
    })
    .await?;

    Ok((token, plaintext))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_hashes_are_deterministic_and_do_not_contain_the_token() {
        let token = "al_example";

        assert_eq!(hash_token(token), hash_token(token));
        assert_ne!(hash_token(token), token);
        assert_eq!(hash_token(token).len(), 64);
    }

    #[test]
    fn only_prefixed_sixty_four_character_secrets_are_accepted() {
        assert!(!has_valid_format("short"));
        assert!(has_valid_format(&format!("{TOKEN_PREFIX}{}", laravel::str::random(64))));
    }
}
