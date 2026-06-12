CREATE TABLE IF NOT EXISTS settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS games (
  app_id INTEGER PRIMARY KEY,
  title TEXT NOT NULL,
  capsule_url TEXT,
  last_seen_iso TEXT
);

CREATE TABLE IF NOT EXISTS wishlist_items (
  app_id INTEGER PRIMARY KEY,
  title TEXT NOT NULL,
  capsule_url TEXT,
  added_iso TEXT,
  active INTEGER NOT NULL DEFAULT 1,
  last_synced_iso TEXT
);

CREATE TABLE IF NOT EXISTS library_items (
  app_id INTEGER PRIMARY KEY,
  title TEXT NOT NULL,
  capsule_url TEXT,
  playtime_forever_minutes INTEGER NOT NULL,
  achievement_unlocked INTEGER,
  achievement_total INTEGER,
  last_synced_iso TEXT
);

CREATE TABLE IF NOT EXISTS price_snapshots (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  app_id INTEGER NOT NULL,
  captured_at_iso TEXT NOT NULL,
  steam_amount_cents INTEGER,
  best_amount_cents INTEGER,
  currency TEXT NOT NULL DEFAULT 'USD',
  best_store TEXT,
  best_store_url TEXT,
  discount_percent INTEGER NOT NULL DEFAULT 0,
  historical_low_cents INTEGER,
  is_new_historical_low INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS itad_mappings (
  app_id INTEGER PRIMARY KEY,
  itad_game_id TEXT NOT NULL,
  title TEXT,
  mapped_at_iso TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS achievement_summaries (
  app_id INTEGER PRIMARY KEY,
  unlocked INTEGER,
  total INTEGER,
  percent_complete REAL,
  last_synced_iso TEXT
);

CREATE TABLE IF NOT EXISTS achievement_details (
  app_id INTEGER NOT NULL,
  api_name TEXT NOT NULL,
  display_name TEXT,
  description TEXT,
  unlocked INTEGER NOT NULL,
  unlock_time INTEGER,
  icon_url TEXT,
  last_synced_iso TEXT,
  PRIMARY KEY (app_id, api_name)
);

CREATE TABLE IF NOT EXISTS stats_snapshots (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  app_id INTEGER NOT NULL,
  stat_name TEXT NOT NULL,
  stat_value REAL NOT NULL,
  captured_at_iso TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS alert_rules (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  app_id INTEGER,
  target_amount_cents INTEGER,
  global_discount_percent INTEGER,
  active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS alert_events (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  app_id INTEGER NOT NULL,
  store TEXT NOT NULL,
  amount_cents INTEGER NOT NULL,
  reason TEXT NOT NULL,
  emitted_at_iso TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sync_runs (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  started_at_iso TEXT NOT NULL,
  finished_at_iso TEXT,
  status TEXT NOT NULL,
  message TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_price_snapshots_app_time ON price_snapshots(app_id, captured_at_iso);
CREATE INDEX IF NOT EXISTS idx_stats_snapshots_app_time ON stats_snapshots(app_id, captured_at_iso);
CREATE INDEX IF NOT EXISTS idx_alert_events_app ON alert_events(app_id);
