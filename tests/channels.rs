use app::models::User;
use laravel::testing::prelude::*;

fn with_reverb() -> Application {
    app::testing::configure()
        .with_env("BROADCAST_CONNECTION", "reverb")
        .create()
}

#[laravel::test(app = with_reverb)]
async fn private_user_channels_require_the_matching_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let own_channel = format!("private-users.{}", user.id);
    let other_channel = format!("private-users.{}", other.id);

    app.post("/broadcasting/auth")
        .form([("socket_id", "123.456"), ("channel_name", &own_channel)])
        .await
        .assert_forbidden();

    app.post("/broadcasting/auth")
        .acting_as(&user)
        .form([("socket_id", "123.456"), ("channel_name", &other_channel)])
        .await
        .assert_forbidden();

    app.post("/broadcasting/auth")
        .acting_as(&user)
        .form([("socket_id", "123.456"), ("channel_name", &own_channel)])
        .await
        .assert_ok();

    Ok(())
}
