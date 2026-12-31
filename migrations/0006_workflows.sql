CREATE TABLE IF NOT EXISTS workflows (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  definition_json TEXT NOT NULL,
  is_default INTEGER NOT NULL DEFAULT 0 CHECK (is_default IN (0,1)),
  enabled INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0,1)),
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS ux_workflows_single_default ON workflows(is_default) WHERE is_default = 1;

CREATE TABLE IF NOT EXISTS workflow_executions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  workflow_id INTEGER REFERENCES workflows(id) ON DELETE SET NULL,
  workflow_snapshot_json TEXT NOT NULL,
  account_id TEXT NOT NULL,
  order_id TEXT NOT NULL,
  rule_id INTEGER,
  status TEXT NOT NULL DEFAULT 'pending'
    CHECK (status IN ('pending','running','waiting','completed','failed','cancelled')),
  current_node_id TEXT,
  waiting_for_reply INTEGER NOT NULL DEFAULT 0 CHECK (waiting_for_reply IN (0,1)),
  expected_keywords_json TEXT,
  context_json TEXT NOT NULL DEFAULT '{}',
  last_error TEXT,
  started_at INTEGER,
  finished_at INTEGER,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_executions_order ON workflow_executions(order_id);
CREATE INDEX IF NOT EXISTS idx_executions_account_status ON workflow_executions(account_id, status);
CREATE INDEX IF NOT EXISTS idx_executions_waiting ON workflow_executions(status, waiting_for_reply);
CREATE INDEX IF NOT EXISTS idx_executions_workflow ON workflow_executions(workflow_id, created_at DESC);
CREATE UNIQUE INDEX IF NOT EXISTS ux_active_execution_per_order
  ON workflow_executions(order_id) WHERE status IN ('pending','running','waiting');

CREATE TABLE IF NOT EXISTS workflow_steps (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  execution_id INTEGER NOT NULL REFERENCES workflow_executions(id) ON DELETE CASCADE,
  seq INTEGER NOT NULL,
  node_id TEXT NOT NULL,
  node_type TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('running','success','failed','waiting','skipped')),
  output_path TEXT,
  detail_json TEXT,
  error_message TEXT,
  started_at INTEGER,
  finished_at INTEGER,
  UNIQUE(execution_id, seq)
);
CREATE INDEX IF NOT EXISTS idx_steps_execution_seq ON workflow_steps(execution_id, seq);
