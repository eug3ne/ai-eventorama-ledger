use laravel::event::Event;
use laravel::time::Timestamp;

#[derive(Event)]
#[event(broadcast(private = "users.{user_id}"))]
pub struct FoundationVerified {
    pub user_id: u64,
    pub checked_at: Timestamp,
}
