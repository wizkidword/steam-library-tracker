use steam_library_tracker_lib::alerts::{should_emit_alert, AlertFingerprint};

#[test]
fn suppresses_same_game_store_price_alert() {
    let existing = AlertFingerprint {
        app_id: 10,
        store: "Steam".into(),
        amount_cents: 999,
    };

    assert!(!should_emit_alert(&existing, &[existing.clone()]));
}
