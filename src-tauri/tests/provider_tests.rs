use steam_library_tracker_lib::itad::{
    parse_lookup_response, parse_prices_response, parse_shop_lookup_response,
};
use steam_library_tracker_lib::steam::{
    parse_owned_games, parse_store_details, parse_store_price, parse_store_search, parse_wishlist,
};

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

#[test]
fn parses_public_steam_wishlist() {
    let json = r#"{"10":{"name":"Zero Minutes","capsule":"https://cdn.example/10.jpg"},"20":{"name":"Builder Game"}}"#;
    let wishlist = parse_wishlist(json).unwrap();

    assert_eq!(wishlist.len(), 2);
    assert_eq!(wishlist[0].app_id, 10);
    assert_eq!(wishlist[0].title, "Zero Minutes");
    assert_eq!(
        wishlist[0].capsule_url.as_deref(),
        Some("https://cdn.example/10.jpg")
    );
}

#[test]
fn parses_steam_wishlist_service_response() {
    let json =
        r#"{"response":{"items":[{"appid":7000,"priority":0},{"appid":8000,"priority":0}]}}"#;
    let wishlist = parse_wishlist(json).unwrap();

    assert_eq!(wishlist.len(), 2);
    assert_eq!(wishlist[0].app_id, 7000);
    assert_eq!(wishlist[0].title, "Steam app 7000");
}

#[test]
fn parses_steam_store_details_for_wishlist_enrichment() {
    let json = r#"{"7000":{"success":true,"data":{"name":"Tomb Raider: Legend","header_image":"https://cdn.example/header.jpg","price_overview":{"currency":"USD","final":97,"discount_percent":87}}}}"#;
    let details = parse_store_details(json, 7000).unwrap().unwrap();

    assert_eq!(details.title, "Tomb Raider: Legend");
    assert_eq!(
        details.capsule_url.as_deref(),
        Some("https://cdn.example/header.jpg")
    );
    assert_eq!(details.price.unwrap().amount_cents, 97);
}

#[test]
fn parses_steam_store_search_results() {
    let json = r#"{
        "total": 2,
        "items": [{
            "type": "app",
            "name": "Hades",
            "id": 1145360,
            "price": {"currency": "USD", "initial": 2499, "final": 999},
            "tiny_image": "https://cdn.example/hades.jpg"
        },{
            "type": "bundle",
            "name": "Hades Bundle",
            "id": 999
        }]
    }"#;

    let results = parse_store_search(json).unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].app_id, 1145360);
    assert_eq!(results[0].title, "Hades");
    assert_eq!(
        results[0].capsule_url.as_deref(),
        Some("https://cdn.example/hades.jpg")
    );
    assert_eq!(results[0].price.as_ref().unwrap().amount_cents, 999);
    assert_eq!(results[0].price.as_ref().unwrap().discount_percent, 60);
}

#[test]
fn parses_itad_steam_shop_lookup() {
    let json = r#"{"app/10":"018d-test","app/20":null}"#;
    let mappings = parse_shop_lookup_response(json).unwrap();

    assert_eq!(mappings.get(&10).map(String::as_str), Some("018d-test"));
    assert!(!mappings.contains_key(&20));
}

#[test]
fn parses_itad_prices_response() {
    let json = r#"[{
        "id":"018d-test",
        "historyLow":{"all":{"amount":4.99,"amountInt":499,"currency":"USD"}},
        "deals":[{
            "shop":{"id":61,"name":"Steam"},
            "price":{"amount":9.99,"amountInt":999,"currency":"USD"},
            "regular":{"amount":19.99,"amountInt":1999,"currency":"USD"},
            "cut":50,
            "url":"https://itad.link/steam"
        },{
            "shop":{"id":6,"name":"Fanatical"},
            "price":{"amount":7.99,"amountInt":799,"currency":"USD"},
            "regular":{"amount":19.99,"amountInt":1999,"currency":"USD"},
            "cut":60,
            "url":"https://itad.link/fanatical"
        }]
    }]"#;

    let prices = parse_prices_response(json).unwrap();

    assert_eq!(prices[0].game_id, "018d-test");
    assert_eq!(prices[0].best_price.amount_cents, 799);
    assert_eq!(prices[0].best_store, "Fanatical");
    assert_eq!(prices[0].discount_percent, 60);
    assert_eq!(prices[0].historical_low.as_ref().unwrap().amount_cents, 499);
    assert_eq!(prices[0].price_options.len(), 2);
    assert_eq!(prices[0].price_options[0].store, "Steam");
    assert!(prices[0].price_options[0].is_steam);
    assert_eq!(prices[0].price_options[1].store, "Fanatical");
    assert_eq!(
        prices[0].price_options[1].url.as_deref(),
        Some("https://itad.link/fanatical")
    );
}
