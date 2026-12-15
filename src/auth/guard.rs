use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Dates;

use crate::{
    auth::tokens::{has_valid_format, hash_token},
    models::{ApiToken, User},
};

#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        if !has_valid_format(token) {
            return Ok(None);
        }

        let Some(mut record) = ApiToken::first_where(ApiToken::token_hash.eq(hash_token(token))).await? else {
            return Ok(None);
        };

        if record.revoked_at.is_some()
            || record
                .expires_at
                .as_ref()
                .is_some_and(|expires_at| expires_at.is_past())
        {
            return Ok(None);
        }

        update!(record {
            last_used_at: Some(laravel::now().timestamp())
        })
        .await?;

        User::find(record.user_id).await
    }
}
