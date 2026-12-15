use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::User;

pub fn routes(channel: &mut Channels) {
    channel.private("users.{user}", own_user);
}

async fn own_user(Params(user_id): Params<u64>, user: Authenticated<User>) -> bool {
    user.id == user_id
}
