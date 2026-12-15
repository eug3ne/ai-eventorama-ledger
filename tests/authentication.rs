use app::{
    auth::tokens,
    models::{ApiToken, User},
};
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn users_can_register_with_a_normalized_email(app: Application) {
    app.post("/register")
        .form([
            ("name", "Test User"),
            ("email", "TEST@EXAMPLE.COM"),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
        ])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    app.assert_database_has(
        "users",
        json!({
            "name": "Test User",
            "email": "test@example.com",
        }),
    )
    .await;
}

#[laravel::test]
async fn registration_validates_input(app: Application) {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Test User"),
            ("email", "not-an-email"),
            ("password", "secret-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email", "password"])
        .assert_session_missing_input("password");
}

#[laravel::test]
async fn users_can_log_in_and_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_guest();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn dashboard_requires_authentication(app: Application) -> laravel::Result<()> {
    app.get("/dashboard").await.assert_redirect_to("/login");

    let user = User::factory().create().await?;
    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard");

    Ok(())
}

#[laravel::test]
async fn bearer_tokens_authenticate_api_requests(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (_token, plaintext) = tokens::issue(&user, "API test", 30).await?;

    app.get("/api/me").await.assert_unauthorized();

    app.get("/api/me")
        .token(&plaintext)
        .await
        .assert_ok()
        .assert_json_path("data.id", user.id)
        .assert_json_path("data.email", &user.email)
        .assert_json_missing_path("data.password");

    Ok(())
}

#[laravel::test]
async fn revoked_and_expired_tokens_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let (mut revoked, plaintext) = tokens::issue(&user, "Revoked", 30).await?;
    update!(revoked {
        revoked_at: Some(laravel::now().timestamp())
    })
    .await?;
    app.get("/api/me").token(&plaintext).await.assert_unauthorized();

    let (mut expired, plaintext) = tokens::issue(&user, "Expired", 30).await?;
    update!(expired {
        expires_at: Some(laravel::now().minus(1.day()).timestamp())
    })
    .await?;
    app.get("/api/me").token(&plaintext).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn users_can_only_view_their_own_api_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (_token, plaintext) = tokens::issue(&user, "API test", 30).await?;

    app.get(format!("/api/users/{}", user.id))
        .token(&plaintext)
        .await
        .assert_ok()
        .assert_json_path("data.id", user.id);

    app.get(format!("/api/users/{}", other.id))
        .token(&plaintext)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn token_commands_issue_and_revoke_credentials(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.command(&format!("tokens:create {} \"CLI token\" --expires-in-days=14", user.id))
        .await
        .assert_successful()
        .assert_output_contains("Bearer token: al_");

    let token = ApiToken::first_where(ApiToken::name.eq("CLI token"))
        .await?
        .expect("token should be stored");

    app.command(&format!("tokens:revoke {}", token.id))
        .await
        .assert_successful();

    let token = ApiToken::find_or_fail(token.id).await?;
    assert!(token.revoked_at.is_some());

    Ok(())
}
