CREATE TABLE IF NOT EXISTS orders (
  order_id TEXT PRIMARY KEY,
  account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  conversation_id INTEGER REFERENCES conversations(id) ON DELETE SET NULL,
  chat_id TEXT,
  item_id TEXT,
  item_title TEXT,
  item_image_url TEXT,
  price_cents INTEGER,
  currency TEXT NOT NULL DEFAULT 'CNY',
  quantity INTEGER NOT NULL DEFAULT 1,
  buyer_id TEXT,
  buyer_nickname TEXT,
  platform_status INTEGER,
  status_key TEXT NOT NULL DEFAULT 'unknown'
    CHECK (status_key IN ('pending_payment','paid','pending_shipment','pending_receipt','completed','closed','unknown')),
  status_text TEXT,
  order_at INTEGER,
  pay_at INTEGER,
  ship_at INTEGER,
  complete_at INTEGER,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_orders_account_created ON orders(account_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_orders_status ON orders(status_key);
CREATE INDEX IF NOT EXISTS idx_orders_buyer ON orders(buyer_id);
CREATE INDEX IF NOT EXISTS idx_orders_conversation ON orders(conversation_id);
