use laravel::prelude::*;

use crate::{
    foundation::api::ApiResponse,
    models::{User, UserPolicy, UserSummary},
};

pub async fn me(Authenticated(user): Authenticated<User>) -> Json<ApiResponse<UserSummary>> {
    Json(ApiResponse::new(UserSummary::from(&user)))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    target: User,
) -> laravel::Result<Json<ApiResponse<UserSummary>>> {
    user.authorize(UserPolicy::view, &target).await?;

    Ok(Json(ApiResponse::new(UserSummary::from(&target))))
}
