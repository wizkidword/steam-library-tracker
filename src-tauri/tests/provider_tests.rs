use steam_library_tracker_lib::itad::parse_lookup_response;
use steam_library_tracker_lib::steam::{parse_owned_games, parse_store_price};

#[test]
fn parses_owned_games_playtime() {
    let json = r#"{"response":{"game_count":1,"games":[{"appid":10,"name":"Zero Minutes","playtime_forever":0}]}}"#;
    let games = parse_owned_games(json).unwrap();
    assert_eq!(games[0].app_id, 10);
    assert_eq!(games[0].playtime_forever_minutes, 0);
}

#[test]
fn parses_steam_store_price() {
    let json = r#"{"10":{"success":true,"data":{"price_overview":{"currency":"USD","initial":1999,"final":999,"discount_percent":50,"final_formatted":"$9.99"}}}}"#;
    let price = parse_store_price(json, 10).unwrap();
    assert_eq!(price.amount_cents, 999);
    assert_eq!(price.discount_percent, 50);
}

#[test]
fn parses_itad_lookup() {
    let json = r#"{"found":true,"game":{"id":"018d-test","title":"Zero Minutes"}}"#;
    let lookup = parse_lookup_response(json).unwrap();
    assert_eq!(lookup.game_id.unwrap(), "018d-test");
}
