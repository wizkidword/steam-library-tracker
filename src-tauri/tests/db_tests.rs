use steam_library_tracker_lib::db::{init_test_db, Repository};
use steam_library_tracker_lib::models::{LibraryGameDto, MoneyDto, SyncRunDto, WishlistDealDto};

#[tokio::test]
async fn writes_and_reads_library_games() {
    let pool = init_test_db().await.unwrap();
    let repo = Repository::new(pool);
    repo.upsert_library_games(&[LibraryGameDto {
        app_id: 10,
        title: "Zero Minutes".into(),
        capsule_url: None,
        playtime_forever_minutes: 0,
        achievement_unlocked: Some(0),
        achievement_total: Some(10),
        last_synced_iso: Some("2026-06-11T20:21:00.000Z".into()),
    }])
    .await
    .unwrap();

    let games = repo.list_library_games().await.unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].playtime_forever_minutes, 0);
}

#[tokio::test]
async fn library_refresh_replaces_stale_games() {
    let pool = init_test_db().await.unwrap();
    let repo = Repository::new(pool);
    repo.upsert_library_games(&[LibraryGameDto {
        app_id: 10,
        title: "Old Fake Game".into(),
        capsule_url: None,
        playtime_forever_minutes: 0,
        achievement_unlocked: None,
        achievement_total: None,
        last_synced_iso: Some("2026-06-11T20:21:00.000Z".into()),
    }])
    .await
    .unwrap();
    repo.upsert_library_games(&[LibraryGameDto {
        app_id: 20,
        title: "Real Game".into(),
        capsule_url: None,
        playtime_forever_minutes: 10,
        achievement_unlocked: None,
        achievement_total: None,
        last_synced_iso: Some("2026-06-12T13:21:00.000Z".into()),
    }])
    .await
    .unwrap();

    let games = repo.list_library_games().await.unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].app_id, 20);
}

#[tokio::test]
async fn wishlist_refresh_deactivates_stale_games() {
    let pool = init_test_db().await.unwrap();
    let repo = Repository::new(pool);
    repo.upsert_wishlist_deals(&[WishlistDealDto {
        app_id: 10,
        title: "Old Wishlist Game".into(),
        capsule_url: None,
        steam_price: Some(MoneyDto {
            amount_cents: 1999,
            currency: "USD".into(),
        }),
        best_price: None,
        best_store: None,
        best_store_url: None,
        discount_percent: 0,
        historical_low: None,
        is_new_historical_low: false,
        target_price: None,
        alert_state: "none".into(),
        last_refreshed_iso: Some("2026-06-11T20:21:00.000Z".into()),
    }])
    .await
    .unwrap();
    repo.upsert_wishlist_deals(&[]).await.unwrap();

    assert!(repo.list_wishlist_deals().await.unwrap().is_empty());
}

#[tokio::test]
async fn writes_sync_runs() {
    let pool = init_test_db().await.unwrap();
    let repo = Repository::new(pool);
    repo.insert_sync_run(&SyncRunDto {
        id: 0,
        started_at_iso: "2026-06-11T20:21:00.000Z".into(),
        finished_at_iso: Some("2026-06-11T20:21:18.000Z".into()),
        status: "success".into(),
        message: "ok".into(),
    })
    .await
    .unwrap();

    assert_eq!(repo.list_sync_runs().await.unwrap()[0].status, "success");
}
