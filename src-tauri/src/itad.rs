use std::collections::HashMap;

use serde::Deserialize;
use url::Url;

use crate::error::AppError;
use crate::models::{MoneyDto, PriceOptionDto};

#[derive(Debug, Clone)]
pub struct ItadLookup {
    pub found: bool,
    pub game_id: Option<String>,
    pub title: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ItadPriceOverview {
    pub game_id: String,
    pub best_price: MoneyDto,
    pub best_store: String,
    pub best_store_url: Option<String>,
    pub price_options: Vec<PriceOptionDto>,
    pub discount_percent: i64,
    pub historical_low: Option<MoneyDto>,
    pub is_new_historical_low: bool,
}

#[derive(Clone)]
pub struct ItadClient {
    http: reqwest::Client,
}

impl ItadClient {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::new(),
        }
    }

    pub async fn lookup_by_steam_appid(
        &self,
        app_id: i64,
        api_key: &str,
    ) -> Result<ItadLookup, AppError> {
        let url = Url::parse_with_params(
            "https://api.isthereanydeal.com/games/lookup/v1",
            &[("appid", app_id.to_string()), ("key", api_key.to_string())],
        )
        .map_err(|error| AppError::Provider(error.to_string()))?;

        let text = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|error| AppError::Provider(error.to_string()))?
            .text()
            .await
            .map_err(|error| AppError::Provider(error.to_string()))?;

        parse_lookup_response(&text)
    }

    pub async fn lookup_steam_appids(
        &self,
        app_ids: &[i64],
        api_key: &str,
    ) -> Result<HashMap<i64, String>, AppError> {
        let mut mappings = HashMap::new();

        for chunk in app_ids.chunks(200) {
            let url = Url::parse_with_params(
                "https://api.isthereanydeal.com/lookup/id/shop/61/v1",
                &[("key", api_key.to_string())],
            )
            .map_err(|error| AppError::Provider(error.to_string()))?;
            let body = chunk
                .iter()
                .map(|app_id| format!("app/{app_id}"))
                .collect::<Vec<_>>();
            let text = self
                .http
                .post(url)
                .json(&body)
                .send()
                .await
                .map_err(|error| AppError::Provider(error.to_string()))?
                .text()
                .await
                .map_err(|error| AppError::Provider(error.to_string()))?;

            mappings.extend(parse_shop_lookup_response(&text)?);
        }

        Ok(mappings)
    }

    pub async fn prices_for_game_ids(
        &self,
        game_ids: &[String],
        api_key: &str,
    ) -> Result<Vec<ItadPriceOverview>, AppError> {
        let mut prices = Vec::new();

        for chunk in game_ids.chunks(200) {
            let url = Url::parse_with_params(
                "https://api.isthereanydeal.com/games/prices/v3",
                &[
                    ("key", api_key.to_string()),
                    ("country", "US".to_string()),
                    ("vouchers", "true".to_string()),
                ],
            )
            .map_err(|error| AppError::Provider(error.to_string()))?;
            let body = chunk.to_vec();
            let text = self
                .http
                .post(url)
                .json(&body)
                .send()
                .await
                .map_err(|error| AppError::Provider(error.to_string()))?
                .text()
                .await
                .map_err(|error| AppError::Provider(error.to_string()))?;

            prices.extend(parse_prices_response(&text)?);
        }

        Ok(prices)
    }
}

impl Default for ItadClient {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Deserialize)]
struct LookupResponse {
    found: bool,
    game: Option<LookupGame>,
}

#[derive(Deserialize)]
struct LookupGame {
    id: String,
    title: String,
}

pub fn parse_lookup_response(json: &str) -> Result<ItadLookup, AppError> {
    let response: LookupResponse =
        serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;
    Ok(ItadLookup {
        found: response.found,
        game_id: response.game.as_ref().map(|game| game.id.clone()),
        title: response.game.map(|game| game.title),
    })
}

pub fn parse_shop_lookup_response(json: &str) -> Result<HashMap<i64, String>, AppError> {
    let response: HashMap<String, Option<String>> =
        serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;

    Ok(response
        .into_iter()
        .filter_map(|(shop_id, game_id)| {
            let app_id = shop_id.strip_prefix("app/")?.parse::<i64>().ok()?;
            game_id.map(|game_id| (app_id, game_id))
        })
        .collect())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PricesGame {
    id: String,
    history_low: Option<HistoryLow>,
    deals: Option<Vec<PriceDeal>>,
}

#[derive(Deserialize)]
struct HistoryLow {
    all: Option<PriceValue>,
}

#[derive(Deserialize)]
struct PriceDeal {
    shop: PriceShop,
    price: PriceValue,
    cut: Option<i64>,
    url: Option<String>,
}

#[derive(Deserialize)]
struct PriceShop {
    id: Option<i64>,
    name: String,
}

#[derive(Deserialize)]
struct PriceValue {
    #[serde(rename = "amountInt")]
    amount_int: i64,
    currency: String,
}

pub fn parse_prices_response(json: &str) -> Result<Vec<ItadPriceOverview>, AppError> {
    let response: Vec<PricesGame> =
        serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;

    Ok(response
        .into_iter()
        .filter_map(|game| {
            let best_deal = game
                .deals?
                .into_iter()
                .map(price_option_from_deal)
                .collect::<Vec<_>>();
            let price_options = sort_price_options(best_deal);
            let best_option = price_options
                .iter()
                .min_by_key(|option| option.price.amount_cents)?
                .clone();
            let historical_low = game
                .history_low
                .and_then(|history_low| history_low.all)
                .map(|price| MoneyDto {
                    amount_cents: price.amount_int,
                    currency: price.currency,
                });
            let is_new_historical_low = historical_low
                .as_ref()
                .map(|low| low.amount_cents == best_option.price.amount_cents)
                .unwrap_or(false);

            Some(ItadPriceOverview {
                game_id: game.id,
                best_price: best_option.price,
                best_store: best_option.store,
                best_store_url: best_option.url,
                price_options,
                discount_percent: best_option.discount_percent,
                historical_low,
                is_new_historical_low,
            })
        })
        .collect())
}

fn price_option_from_deal(deal: PriceDeal) -> PriceOptionDto {
    let is_steam = deal.shop.id == Some(61) || deal.shop.name.eq_ignore_ascii_case("steam");
    PriceOptionDto {
        store: deal.shop.name,
        price: MoneyDto {
            amount_cents: deal.price.amount_int,
            currency: deal.price.currency,
        },
        url: deal.url,
        discount_percent: deal.cut.unwrap_or(0),
        is_steam,
    }
}

fn sort_price_options(mut options: Vec<PriceOptionDto>) -> Vec<PriceOptionDto> {
    options.sort_by(|left, right| {
        right
            .is_steam
            .cmp(&left.is_steam)
            .then_with(|| left.price.amount_cents.cmp(&right.price.amount_cents))
            .then_with(|| left.store.cmp(&right.store))
    });
    options
}
