CREATE TABLE IF NOT EXISTS conversations (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  chat_id TEXT NOT NULL,
  buyer_id TEXT,
  buyer_name TEXT,
  buyer_avatar_url TEXT,
  last_message TEXT,
  last_message_at INTEGER NOT NULL DEFAULT 0,
  unread_count INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  UNIQUE(account_id, chat_id)
);
CREATE INDEX IF NOT EXISTS idx_conversations_account_time ON conversations(account_id, last_message_at DESC);
CREATE INDEX IF NOT EXISTS idx_conversations_buyer ON conversations(buyer_id);

CREATE TABLE IF NOT EXISTS messages (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  conversation_id INTEGER NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
  account_id TEXT NOT NULL,
  chat_id TEXT NOT NULL,
  sender_id TEXT,
  sender_name TEXT,
  direction TEXT NOT NULL CHECK (direction IN ('in','out')),
  content TEXT NOT NULL,
  msg_id TEXT,
  source TEXT NOT NULL DEFAULT 'sync' CHECK (source IN ('sync','push','api','outbound')),
  platform_time_at INTEGER,
  raw_json TEXT,
  created_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_messages_conversation_time ON messages(conversation_id, created_at);
CREATE INDEX IF NOT EXISTS idx_messages_account_chat_time ON messages(account_id, chat_id, created_at);
CREATE UNIQUE INDEX IF NOT EXISTS ux_messages_msg_id ON messages(conversation_id, msg_id) WHERE msg_id IS NOT NULL;

CREATE TABLE IF NOT EXISTS user_avatars (
  user_id TEXT PRIMARY KEY,
  display_name TEXT,
  avatar_url TEXT,
  ip_location TEXT,
  introduction TEXT,
  updated_at INTEGER NOT NULL
);
