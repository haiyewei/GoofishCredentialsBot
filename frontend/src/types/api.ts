export type PaletteMode = 'light' | 'dark';

export interface UserInfo {
  id: number;
  username: string;
  role: string;
}

export interface AccountView {
  id: string;
  name: string;
  platformUserId?: string | null;
  nickname?: string | null;
  avatarUrl?: string | null;
  remark: string;
  enabled: boolean;
  hasCookies: boolean;
  createdAt: number;
  updatedAt: number;
  status: {
    accountId: string;
    connected: boolean;
    lastHeartbeatAt?: number | null;
    lastTokenRefreshAt?: number | null;
    lastError?: string | null;
    connectedAt?: number | null;
    updatedAt: number;
  };
}

export interface Order {
  orderId: string;
  accountId: string;
  conversationId?: number | null;
  chatId?: string | null;
  itemId?: string | null;
  itemTitle?: string | null;
  itemImageUrl?: string | null;
  priceCents?: number | null;
  currency: string;
  quantity: number;
  buyerId?: string | null;
  buyerNickname?: string | null;
  statusKey: string;
  statusText?: string | null;
  orderAt?: number | null;
  payAt?: number | null;
  shipAt?: number | null;
  completeAt?: number | null;
  createdAt: number;
  updatedAt: number;
}

export interface Conversation {
  id: number;
  accountId: string;
  chatId: string;
  buyerId?: string | null;
  buyerName?: string | null;
  buyerAvatarUrl?: string | null;
  lastMessage?: string | null;
  lastMessageAt: number;
  unreadCount: number;
}

export interface Message {
  id: number;
  conversationId: number;
  senderId?: string | null;
  senderName?: string | null;
  direction: 'in' | 'out';
  content: string;
  createdAt: number;
  source: string;
  messageType: string;
  mediaUrl?: string | null;
  platformTimeAt?: number | null;
}

export interface AutoReplyRule {
  id: number;
  accountId?: string | null;
  name: string;
  enabled: boolean;
  priority: number;
  matchType: 'exact' | 'contains' | 'regex' | 'ai';
  matchPattern: string;
  replyContent?: string | null;
  excludeMatch: boolean;
}

export interface ApiConfig {
  url: string;
  method?: string;
  headers?: Record<string, string>;
  body?: string;
  responseField?: string;
}

export interface AutoSellRule {
  id: number;
  accountId?: string | null;
  name: string;
  enabled: boolean;
  priority: number;
  itemId?: string | null;
  triggerOn: 'paid' | 'confirmed';
  deliveryType: 'fixed' | 'stock' | 'api';
  deliveryContent?: string | null;
  apiConfig?: ApiConfig | null;
  workflowId?: number | null;
  stockStats?: { total: number; used: number; available: number };
}

export interface StockItem {
  id: number;
  ruleId: number;
  content: string;
  status: string;
  usedOrderId?: string | null;
  usedAt?: number | null;
  createdAt: number;
}

export interface DeliveryLog {
  id: number;
  ruleId?: number | null;
  orderId?: string | null;
  accountId?: string | null;
  deliveryType?: string | null;
  contentSnapshot?: string | null;
  status: string;
  errorMessage?: string | null;
  createdAt: number;
}

export interface WorkflowNodeDef {
  id: string;
  type: string;
  name: string;
  config: Record<string, unknown>;
  x: number;
  y: number;
}

export interface WorkflowEdgeDef {
  id: string;
  from: string;
  fromPort: string;
  to: string;
  toPort: string;
}

export interface WorkflowDefinition {
  schemaVersion: number;
  nodes: WorkflowNodeDef[];
  edges: WorkflowEdgeDef[];
}

export interface Workflow {
  id: number;
  name: string;
  description: string;
  definition: WorkflowDefinition;
  isDefault: boolean;
  enabled: boolean;
  createdAt: number;
  updatedAt: number;
}

export interface WorkflowExecution {
  id: number;
  workflowId?: number | null;
  accountId: string;
  orderId: string;
  ruleId?: number | null;
  status: string;
  currentNodeId?: string | null;
  waitingForReply: boolean;
  context: Record<string, unknown>;
  lastError?: string | null;
  startedAt?: number | null;
  createdAt: number;
  updatedAt: number;
}

export interface WorkflowStep {
  id: number;
  executionId: number;
  seq: number;
  nodeId: string;
  nodeType: string;
  status: string;
  outputPath?: string | null;
  detail?: unknown;
  errorMessage?: string | null;
  startedAt?: number | null;
}

export interface Settings {
  aiEnabled: boolean;
  aiBaseUrl: string;
  aiModel: string;
  aiSystemPrompt: string;
  aiApiKeyConfigured: boolean;
  logLevel: string;
  sessionTtlHours: number;
  appTimezone: string;
}

export interface LogFileInfo {
  name: string;
  size: number;
  modified_at?: string | null;
}

export interface QrStartResponse {
  sessionId: string;
  codeContent: string;
  expiresInSeconds: number;
}

export interface QrPollResponse {
  status: 'waiting' | 'scanned' | 'confirmed' | 'expired' | 'error';
  message?: string;
  account?: AccountView;
}
