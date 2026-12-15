use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::model::update;

use crate::{
    auth::tokens,
    foundation::config::ApiConfig,
    models::{ApiToken, User},
};

/// Issue a bearer token for a user. The plaintext token is displayed once.
#[command("tokens:create")]
pub async fn create(
    /// The ID of the user who owns the token.
    user_id: u64,
    /// A human-readable name for the token.
    name: String,
    /// Override the configured number of days before the token expires.
    #[arg(long)]
    expires_in_days: Option<u32>,
    config: Section<ApiConfig>,
    console: &mut Console,
) -> laravel::Result<()> {
    let user = User::find_or_fail(user_id).await?;
    let ttl_days = expires_in_days.unwrap_or(config.token_ttl_days);
    let (token, plaintext) = tokens::issue(&user, &name, ttl_days).await?;

    console.line(format!("Token ID: {}", token.id));
    console.line(format!("Bearer token: {plaintext}"));
    console.info("Store this token now. It cannot be displayed again.");

    Ok(())
}

/// Revoke a bearer token immediately.
#[command("tokens:revoke")]
pub async fn revoke(
    /// The ID of the token to revoke.
    token_id: u64,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut token = ApiToken::find_or_fail(token_id).await?;

    if token.revoked_at.is_none() {
        update!(token {
            revoked_at: Some(laravel::now().timestamp())
        })
        .await?;
    }

    console.success(format!("Token `{token_id}` revoked."));

    Ok(())
}
