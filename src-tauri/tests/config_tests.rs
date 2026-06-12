use steam_library_tracker_lib::config::{InMemorySecrets, SecretStore, SettingsService};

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

#[tokio::test]
async fn preserves_saved_api_keys_when_resaving_with_blank_key_fields() {
    let secrets = InMemorySecrets::default();
    let service = SettingsService::for_tests(secrets.clone());

    service
        .save_setup("76561198000000000", "steam-key", "itad-key", 50)
        .await
        .unwrap();
    service
        .save_setup("76561198000000001", "", "", 65)
        .await
        .unwrap();

    let setup = service.load_setup().await.unwrap();
    assert_eq!(setup.steam_id, "76561198000000001");
    assert_eq!(setup.default_discount_threshold, 65);
    assert!(setup.has_steam_api_key);
    assert!(setup.has_itad_api_key);
    assert_eq!(
        secrets
            .get_secret("steam_api_key")
            .await
            .unwrap()
            .as_deref(),
        Some("steam-key")
    );
    assert_eq!(
        secrets.get_secret("itad_api_key").await.unwrap().as_deref(),
        Some("itad-key")
    );
}
