use steam_library_tracker_lib::config::{InMemorySecrets, SettingsService};

#[tokio::test]
async fn saves_setup_without_requiring_repeat_entry() {
    let secrets = InMemorySecrets::default();
    let service = SettingsService::for_tests(secrets);

    service
        .save_setup("76561198000000000", "steam-key", "itad-key", 50)
        .await
        .unwrap();
    let setup = service.load_setup().await.unwrap();

    assert_eq!(setup.steam_id, "76561198000000000");
    assert_eq!(setup.default_discount_threshold, 50);
    assert!(setup.has_steam_api_key);
    assert!(setup.has_itad_api_key);
}
