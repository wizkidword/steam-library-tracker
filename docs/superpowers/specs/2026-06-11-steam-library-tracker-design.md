# Steam Library Tracker Design

Date: 2026-06-11

## Summary

Build a local Windows desktop app for tracking a Steam account's wishlist, owned library, unplayed games, achievements, stats, and local history. The app is deal-first: it opens to a Wishlist Deals screen where games can be sorted by current lowest price, compared across Steam and authorized third-party stores, and checked against alert rules.

The app is local-only. It stores configuration, snapshots, and cached data on the user's PC. It refreshes on launch and when the user clicks Refresh; it does not need a background service for version 1.

## Goals

- Show all public Steam wishlist games with current US/USD pricing.
- Compare Steam prices against authorized third-party stores.
- Sort wishlist games low-to-high for same-day buying decisions.
- Save local snapshots on refresh so price, playtime, achievement, and alert history builds over time.
- Track all owned Steam games.
- Provide a strict Unplayed view for owned games with `playtime_forever === 0`.
- Track achievement completion and Steam stats where the Steam API exposes them.
- Fire local Windows notifications for meaningful deal matches after launch/manual refresh.
- Store Steam and IsThereAnyDeal API keys locally so setup is not repeated.

## Non-Goals For Version 1

- Hosted web access or multi-device sync.
- Background refresh while the app is closed.
- Gray-market/keyshop comparison.
- Non-US currency/region support.
- Mobile app support.
- Importing private Steam data through authenticated browser scraping.
- Full Steam client replacement features such as launching games or managing installs.

## Approved Product Direction

Use a deal-first command-center layout.

The home screen is Wishlist Deals, with supporting tabs for Library, Unplayed, Achievements, Stats, History, and Settings. This keeps the daily buying workflow front and center while still building the broader personal collection tracker.

## Platform And Architecture

- Desktop shell: Tauri v2.
- Frontend: React + Vite.
- Local database: SQLite, accessed through a Tauri/Rust persistence layer or Tauri SQL plugin.
- Secrets: Steam API key and IsThereAnyDeal API key stored via Windows Credential Manager through Rust keyring support.
- Preferences: non-secret settings stored in SQLite or Tauri Store.
- Notifications: Tauri notification plugin / native Windows toast notifications.
- Packaging: Windows executable/installer path through Tauri.

## Data Sources

### Steam

- Public profile/game details are required.
- Resolve profile URL/vanity URL to SteamID64 during setup if needed.
- Owned library and playtime come from Steam `IPlayerService/GetOwnedGames`.
- Unplayed games are games where Steam reports `playtime_forever === 0`.
- Achievements and stats come from `ISteamUserStats` endpoints such as `GetPlayerAchievements`, `GetUserStatsForGame`, and schema/global achievement data where useful.
- Some games will not expose achievements or stats. The app must show unsupported/no-data states instead of treating that as a failure.

### Steam Store

- Current Steam Store price uses public store data for app details/price overview with `cc=us`.
- Wishlist import uses the public Steam wishlist/store route for the configured public profile.

### IsThereAnyDeal

- Preferred authorized-store comparison source.
- Use US pricing.
- Use Steam appid lookup where possible to map Steam apps to IsThereAnyDeal game IDs.
- Use price overview/current prices for best authorized-store price and historical-low context.
- Require the user to provide an IsThereAnyDeal API key during setup.

## Refresh Pipeline

Refresh runs on app launch and manual Refresh.

1. Load local settings and secrets.
2. Validate required setup values.
3. Resolve Steam profile URL to SteamID64 if the saved value is not already a SteamID64.
4. Fetch public wishlist app IDs and wishlist metadata.
5. Fetch owned library with app info and playtime.
6. Fetch Steam Store prices for wishlist games.
7. Map wishlist app IDs to IsThereAnyDeal game IDs.
8. Fetch authorized-store best prices and historical-low context.
9. Fetch achievement summaries/details for owned games where appropriate.
10. Fetch per-game stats where Steam exposes them.
11. Write a refresh run log.
12. Persist snapshots for price, library/playtime, achievement, stats, wishlist, and alert state.
13. Evaluate alert rules.
14. Update views and send notifications for qualifying deal matches.

Manual Refresh always runs the full pipeline. Version 1 also runs the pipeline on each app launch.

## Screens

### First-Run Setup

Collect:

- Steam profile URL or SteamID64.
- Steam Web API key.
- IsThereAnyDeal API key.
- Notification permission.
- Default deal threshold.

The setup screen validates credentials by making lightweight test calls before marking setup complete. Once complete, the user does not need to enter these values again unless they change settings.

### Wishlist Deals

Primary version 1 screen.

Columns:

- Game.
- Steam price.
- Best authorized-store price.
- Store name.
- Discount percent.
- Historical-low/new-low indicator.
- Target price status.
- Alert status.
- Last refreshed.

Controls:

- Refresh prices.
- Search.
- Sort low-to-high by best price.
- Sort/filter by discount.
- Filter on sale.
- Filter target met.
- Filter new/near historical low.
- Open Steam store page.
- Open best-store deal page when available.

### Library

Shows all owned games.

Fields:

- Game.
- App ID.
- Total playtime.
- Last synced.
- Achievement completion summary where available.
- Wishlist overlap/status where relevant.

Controls:

- Search.
- Sort by playtime.
- Sort by title.
- Filter unplayed.
- Filter missing achievement data.
- Open detail panel.

### Unplayed

Dedicated view for owned games with exactly zero total minutes played.

This view is also accessible as a Library filter. Snapshot history records when a game leaves the unplayed set.

### Achievements

Shows achievement completion across owned games.

Fields:

- Game.
- Unlocked count.
- Total count.
- Percent complete.
- Last achievement unlock time where available.
- Unsupported/private/error state when applicable.

Detail view:

- Achievement list.
- Locked/unlocked state.
- Unlock time.
- Display name/description/icon where schema data is available.

### Stats

Shows per-game Steam stats where exposed by the game and API.

Because Steam stats support is inconsistent, this screen treats unsupported or no-data states as normal and never blocks the rest of the app.

### History

Shows local snapshots over time.

Initial version:

- Price history per wishlist game.
- Best-store history.
- Alert-hit history.
- Playtime changes.
- Achievement completion changes.
- Refresh run log.

### Settings

Includes:

- Steam profile URL / SteamID64.
- Steam API key management.
- IsThereAnyDeal API key management.
- Default alert threshold.
- Per-game target price management.
- Notification permission/test notification.
- US/USD region lock display.
- Clear cached data.
- Reset app setup.

## Alerts And Notifications

Default notification rule:

- Notify when a wishlist game meets the global meaningful-discount threshold.
- Also notify when a game meets its optional per-game target price.

Recommended default:

- Global threshold: at least 50% off or a new/near historical low.
- Per-game target prices override the global threshold for that game.

Notifications only evaluate after launch/manual refresh in version 1. Avoid repeated duplicate notifications for the same game/store/price within a recent snapshot window.

## Local Data Model

Initial tables or equivalent repositories:

- `settings`: non-secret preferences.
- `games`: canonical Steam app metadata.
- `wishlist_items`: current wishlist membership and metadata.
- `library_items`: owned games and playtime.
- `price_snapshots`: Steam and best authorized-store price over time.
- `itad_mappings`: Steam appid to IsThereAnyDeal game ID.
- `achievement_summaries`: per-game completion summary.
- `achievement_details`: per-achievement status where fetched.
- `stats_snapshots`: per-game stat values where available.
- `alert_rules`: global and per-game alert settings.
- `alert_events`: notifications/matches emitted.
- `sync_runs`: refresh status, timing, and per-provider errors.

## Error Handling

- Show cached data when providers fail.
- Record every refresh as success, partial success, or failed.
- Display provider-specific error states inline.
- Do not clear the main UI because one provider failed.
- Retry safe transient failures with small backoff.
- Rate-limit Steam Store and IsThereAnyDeal calls.
- Treat unsupported achievements/stats as a normal per-game state.
- Show setup guidance if the Steam profile is not public enough for owned games/wishlist.

## UI Direction

The interface is dense, utilitarian, and table-first. This is a personal command center for a large game library, not a marketing page.

Visual principles:

- Left navigation rail.
- Wishlist Deals as the default screen.
- Compact stat summaries above tables.
- Fast sorting/filtering.
- Clear refresh status.
- No decorative hero page.
- Avoid oversized cards for the main library/wishlist views.
- Use detail panels or drawers for per-game information instead of navigating away unnecessarily.

## Testing And Verification

Unit tests:

- Steam response parsers.
- Wishlist parser.
- Steam Store price parser.
- IsThereAnyDeal mapping/price parser.
- Unplayed filter.
- Alert evaluation rules.
- Snapshot diffing.

Persistence tests:

- SQLite migrations.
- Repository reads/writes.
- Refresh run logging.
- Snapshot history queries.

Provider tests:

- Mock Steam library/wishlist responses.
- Mock Steam Store pricing responses.
- Mock IsThereAnyDeal lookup and price responses.
- Partial failure cases.

UI tests:

- First-run setup validation.
- Wishlist low-to-high sorting.
- Deal filters.
- Library/unplayed filtering.
- Refresh progress.
- Error and cached-data states.
- Settings update/clear flows.

Build verification:

- Tauri dev run.
- Production build.
- Windows installer/executable smoke test.
- Notification test from installed app.

## Open Risks

- Steam public wishlist/store endpoints are less formal than the official Web API; implementation isolates this client so fallback parsing or endpoint changes are contained.
- Steam achievements/stats coverage varies by game, and some calls can fail per game.
- Large libraries may require batching, throttling, and progressive loading.
- IsThereAnyDeal mapping may fail for some Steam app IDs; the UI shows Steam-only pricing when comparison data is unavailable.

## Approved Decisions

- Local-only app.
- Windows executable.
- Public Steam profile/wishlist data is acceptable.
- Wishlist Deals is the home screen.
- Include full library, unplayed, achievements, stats, and history in version 1 scope.
- Refresh on launch and manual Refresh only.
- Save snapshots locally.
- Unplayed means exactly zero minutes played.
- Authorized third-party stores only.
- US/USD locked.
- Deal notifications included.
- Notification rules use a global threshold plus optional per-game target prices.
