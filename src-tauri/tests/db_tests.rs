use steam_library_tracker_lib::db::{init_test_db, Repository};
use steam_library_tracker_lib::models::{LibraryGameDto, SyncRunDto};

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
