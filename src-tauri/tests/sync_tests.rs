use steam_library_tracker_lib::db::{init_test_db, Repository};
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
