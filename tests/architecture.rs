use laravel::testing::prelude::*;

use app::{
    adapters::ed25519::Ed25519KeyPair,
    foundation::{
        crypto::{Sign, Verify},
        events::{EventContract, EventMetadata},
    },
};

struct ContractExample;

impl EventContract for ContractExample {
    const NAME: &'static str = "foundation.example";
    const VERSION: u16 = 1;
}

#[laravel::test]
fn foundation_contracts_are_usable_outside_the_http_layer(_app: Application) {
    let key_pair = Ed25519KeyPair::from_bytes([11; 32]);
    let signature = key_pair.sign(b"contract").expect("signing works");
    key_pair.verify(b"contract", &signature).expect("verification works");

    let metadata = EventMetadata::new(ContractExample::VERSION);
    let json = serde_json::to_value(metadata).expect("metadata serializes");

    assert_eq!(ContractExample::NAME, "foundation.example");
    assert_eq!(json["schema_version"], 1);
    assert!(json["id"].is_string());
    assert!(json["occurred_at"].is_string());
}
