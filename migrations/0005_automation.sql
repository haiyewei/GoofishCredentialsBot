CREATE TABLE IF NOT EXISTS autoreply_rules (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  account_id TEXT REFERENCES accounts(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  enabled INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0,1)),
  priority INTEGER NOT NULL DEFAULT 100,
  match_type TEXT NOT NULL CHECK (match_type IN ('exact','contains','regex','ai')),
  match_pattern TEXT NOT NULL DEFAULT '',
  reply_content TEXT,
  exclude_match INTEGER NOT NULL DEFAULT 0 CHECK (exclude_match IN (0,1)),
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_autoreply_account ON autoreply_rules(account_id, enabled, priority);

CREATE TABLE IF NOT EXISTS autosell_rules (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  account_id TEXT REFERENCES accounts(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  enabled INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0,1)),
  priority INTEGER NOT NULL DEFAULT 100,
  item_id TEXT,
  trigger_on TEXT NOT NULL CHECK (trigger_on IN ('paid','confirmed')),
  delivery_type TEXT NOT NULL CHECK (delivery_type IN ('fixed','stock','api')),
  delivery_content TEXT,
  api_config_json TEXT,
  workflow_id INTEGER REFERENCES workflows(id) ON DELETE SET NULL,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_autosell_account ON autosell_rules(account_id, enabled, priority);
CREATE INDEX IF NOT EXISTS idx_autosell_item ON autosell_rules(item_id);
CREATE INDEX IF NOT EXISTS idx_autosell_workflow ON autosell_rules(workflow_id);

CREATE TABLE IF NOT EXISTS stock_items (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  rule_id INTEGER NOT NULL REFERENCES autosell_rules(id) ON DELETE CASCADE,
  content TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'available' CHECK (status IN ('available','used','disabled')),
  used_order_id TEXT,
  used_at INTEGER,
  created_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_stock_rule_status ON stock_items(rule_id, status);
CREATE INDEX IF NOT EXISTS idx_stock_used_order ON stock_items(used_order_id);

CREATE TABLE IF NOT EXISTS delivery_logs (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  rule_id INTEGER REFERENCES autosell_rules(id) ON DELETE SET NULL,
  order_id TEXT,
  account_id TEXT,
  delivery_type TEXT,
  content_snapshot TEXT,
  status TEXT NOT NULL CHECK (status IN ('success','failed','skipped')),
  error_message TEXT,
  created_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_delivery_logs_order ON delivery_logs(order_id);
CREATE INDEX IF NOT EXISTS idx_delivery_logs_account_time ON delivery_logs(account_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_delivery_logs_rule ON delivery_logs(rule_id);
