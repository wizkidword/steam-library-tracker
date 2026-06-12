use steam_library_tracker_lib::db::{init_test_db, Repository};
use steam_library_tracker_lib::models::{MoneyDto, WishlistDealDto};
use steam_library_tracker_lib::sync::{FakeProviders, RefreshOrchestrator};

#[tokio::test]
async fn refresh_persists_library_and_sync_run() {
    let pool = init_test_db().await.unwrap();
    let repo = Repository::new(pool);
    let providers = FakeProviders::with_one_unplayed_game();
    let orchestrator = RefreshOrchestrator::new(repo.clone(), providers);

    let result = orchestrator.refresh_now().await.unwrap();

    assert_eq!(result.status, "success");
    assert_eq!(
        repo.list_library_games().await.unwrap()[0].playtime_forever_minutes,
        0
    );
    assert_eq!(repo.list_sync_runs().await.unwrap()[0].status, "success");
}

#[tokio::test]
async fn refresh_persists_wishlist_deals_and_count_message() {
    let pool = init_test_db().await.unwrap();
    let repo = Repository::new(pool);
    let providers =
        FakeProviders::with_one_unplayed_game().with_wishlist_deals(vec![WishlistDealDto {
            app_id: 20,
            title: "Wishlist Game".into(),
            capsule_url: None,
            steam_price: Some(MoneyDto {
                amount_cents: 1999,
                currency: "USD".into(),
            }),
            best_price: Some(MoneyDto {
                amount_cents: 999,
                currency: "USD".into(),
            }),
            best_store: Some("Fanatical".into()),
            best_store_url: Some("https://example.com/deal".into()),
            price_options: vec![],
            discount_percent: 50,
            historical_low: None,
            is_new_historical_low: false,
            target_price: None,
            alert_state: "none".into(),
            last_refreshed_iso: None,
        }]);
    let orchestrator = RefreshOrchestrator::new(repo.clone(), providers);

    let result = orchestrator.refresh_now().await.unwrap();

    let deals = repo.list_wishlist_deals().await.unwrap();
    assert_eq!(deals.len(), 1);
    assert_eq!(deals[0].title, "Wishlist Game");
    assert_eq!(repo.list_price_history(20).await.unwrap().len(), 1);
    assert_eq!(
        result.message,
        "Refresh complete: 1 library game, 1 wishlist game"
    );
}
