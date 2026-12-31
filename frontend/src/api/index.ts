import type {
  AccountView,
  AutoReplyRule,
  AutoSellRule,
  Conversation,
  DeliveryLog,
  LogFileInfo,
  Message,
  Order,
  QrPollResponse,
  QrStartResponse,
  Settings,
  StockItem,
  UserInfo,
  Workflow,
  WorkflowDefinition,
  WorkflowExecution,
  WorkflowStep,
} from '../types/api';
import { del, get, patch, post } from './client';

export const authApi = {
  status: () =>
    get<{ needsSetup: boolean; authenticated: boolean; user?: UserInfo | null }>('/auth/status'),
  setup: (data: { username: string; password: string; displayName?: string }) =>
    post<{ user: UserInfo }>('/auth/setup', data),
  login: (data: { username: string; password: string }) =>
    post<{ user: UserInfo }>('/auth/login', data),
  logout: () => post<{ success: boolean }>('/auth/logout'),
};

export const systemApi = {
  settings: () => get<{ settings: Settings }>('/system/settings'),
  updateSettings: (data: Partial<Settings> & { aiApiKey?: string; clearAiApiKey?: boolean }) =>
    patch<{ settings: Settings }>('/system/settings', data),
  dashboard: () => get<Record<string, unknown>>('/system/dashboard'),
  testAi: () => post<{ success: boolean }>('/system/ai/test'),
};

export const accountsApi = {
  list: () => get<{ accounts: AccountView[] }>('/accounts'),
  create: (data: { name: string; cookies: string; remark?: string; enabled?: boolean }) =>
    post<{ account: AccountView }>('/accounts', data),
  update: (
    id: string,
    data: Partial<{ name: string; cookies: string; remark: string; enabled: boolean }>,
  ) => patch<{ account: AccountView }>(`/accounts/${id}`, data),
  remove: (id: string) => del<{ success: boolean }>(`/accounts/${id}`),
  connect: (id: string) => post<{ success: boolean }>(`/accounts/${id}/connect`),
  disconnect: (id: string) => post<{ success: boolean }>(`/accounts/${id}/disconnect`),
  restart: (id: string) => post<{ success: boolean }>(`/accounts/${id}/restart`),
  qrStart: (name?: string) => post<QrStartResponse>('/accounts/qr/start', { name }),
  qrPoll: (sessionId: string, name?: string) =>
    get<QrPollResponse>(
      `/accounts/qr/${encodeURIComponent(sessionId)}/poll${name ? `?name=${encodeURIComponent(name)}` : ''}`,
    ),
  refreshProfile: (id: string) => post<{ account: AccountView }>(`/accounts/${id}/profile`),
  goods: (id: string, page = 1) =>
    get<{
      goods: {
        items: {
          itemId: string;
          title: string;
          price?: string;
          imageUrl?: string;
          status?: string;
        }[];
        nextPage: boolean;
        totalCount: number;
      };
    }>(`/accounts/${id}/goods?page=${page}`),
};

export const ordersApi = {
  list: (params: { accountId?: string; status?: string; limit?: number; offset?: number }) => {
    const q = new URLSearchParams();
    Object.entries(params).forEach(([k, v]) => {
      if (v !== undefined && v !== '') q.set(k, String(v));
    });
    return get<{ orders: Order[]; total: number }>(`/orders?${q.toString()}`);
  },
  get: (id: string) => get<{ order: Order }>(`/orders/${encodeURIComponent(id)}`),
  refresh: (id: string) =>
    post<{ order: Order | null }>(`/orders/${encodeURIComponent(id)}/refresh`),
  ship: (id: string, mode: 'virtual' | 'freeshipping') =>
    post<{ success: boolean }>(`/orders/${encodeURIComponent(id)}/ship`, { mode }),
};

export const conversationsApi = {
  list: (params: { accountId?: string; limit?: number; offset?: number } = {}) => {
    const q = new URLSearchParams();
    Object.entries(params).forEach(([k, v]) => {
      if (v !== undefined && v !== '') q.set(k, String(v));
    });
    return get<{ conversations: Conversation[]; total: number }>(`/conversations?${q.toString()}`);
  },
  create: (data: { accountId: string; buyerId: string; itemId?: string; text?: string }) =>
    post<{ conversation: Conversation; message?: Message | null }>('/conversations', data),
  messages: (id: number, limit = 100) =>
    get<{ messages: Message[] }>(`/conversations/${id}/messages?limit=${limit}`),
  send: (id: number, text: string) =>
    post<{ message: Message }>(`/conversations/${id}/messages`, { text }),
  sendImage: (id: number, dataUrl: string, filename: string) =>
    post<{ message: Message }>(`/conversations/${id}/images`, { dataUrl, filename }),
  syncHistory: (id: number) =>
    post<{ conversation: Conversation; synced: number }>(`/conversations/${id}/history`),
  syncProfile: (id: number) => post<{ conversation: Conversation }>(`/conversations/${id}/profile`),
  markRead: (id: number) => post<{ success: boolean }>(`/conversations/${id}/read`),
};

export const autoReplyApi = {
  list: (accountId?: string) =>
    get<{ rules: AutoReplyRule[] }>(
      `/autoreply-rules${accountId ? `?accountId=${encodeURIComponent(accountId)}` : ''}`,
    ),
  create: (data: Partial<AutoReplyRule>) => post<{ rule: AutoReplyRule }>('/autoreply-rules', data),
  update: (id: number, data: Partial<AutoReplyRule>) =>
    patch<{ rule: AutoReplyRule }>(`/autoreply-rules/${id}`, data),
  remove: (id: number) => del<{ success: boolean }>(`/autoreply-rules/${id}`),
};

export const autoSellApi = {
  list: (accountId?: string) =>
    get<{ rules: AutoSellRule[] }>(
      `/autosell-rules${accountId ? `?accountId=${encodeURIComponent(accountId)}` : ''}`,
    ),
  create: (data: Partial<AutoSellRule>) => post<{ rule: AutoSellRule }>('/autosell-rules', data),
  update: (id: number, data: Partial<AutoSellRule>) =>
    patch<{ rule: AutoSellRule }>(`/autosell-rules/${id}`, data),
  remove: (id: number) => del<{ success: boolean }>(`/autosell-rules/${id}`),
  stock: (id: number, status?: string) =>
    get<{ items: StockItem[]; stats: { total: number; used: number; available: number } }>(
      `/autosell-rules/${id}/stock${status ? `?status=${encodeURIComponent(status)}` : ''}`,
    ),
  addStock: (id: number, contents: string) =>
    post<{ added: number; stats: { total: number; used: number; available: number } }>(
      `/autosell-rules/${id}/stock`,
      { contents },
    ),
  removeStock: (id: number) => del<{ success: boolean }>(`/stock/${id}`),
  clearStock: (id: number, onlyUsed: boolean) =>
    del<{ cleared: number; stats: { total: number; used: number; available: number } }>(
      `/autosell-rules/${id}/stock?onlyUsed=${onlyUsed}`,
    ),
  logs: (limit = 50) => get<{ logs: DeliveryLog[] }>(`/delivery-logs?limit=${limit}`),
};

export const workflowsApi = {
  list: () => get<{ workflows: Workflow[] }>('/workflows'),
  create: (data: {
    name: string;
    description?: string;
    definition: WorkflowDefinition;
    isDefault?: boolean;
  }) => post<{ workflow: Workflow; success: boolean }>('/workflows', data),
  update: (
    id: number,
    data: Partial<{
      name: string;
      description: string;
      definition: WorkflowDefinition;
      isDefault: boolean;
      enabled: boolean;
    }>,
  ) => patch<{ workflow: Workflow; success: boolean }>(`/workflows/${id}`, data),
  remove: (id: number) => del<{ success: boolean }>(`/workflows/${id}`),
  setDefault: (id: number) => post<{ success: boolean }>(`/workflows/${id}/default`),
  validate: (id: number) => post<{ valid: boolean; errors: string[] }>(`/workflows/${id}/validate`),
  executions: (id: number, limit = 20) =>
    get<{ executions: WorkflowExecution[] }>(`/workflows/${id}/executions?limit=${limit}`),
  executionDetail: (id: number) =>
    get<{ execution: WorkflowExecution; steps: WorkflowStep[] }>(`/workflow-executions/${id}`),
};

export const logsApi = {
  list: (params: { file?: string; level?: string; keyword?: string; limit?: number } = {}) => {
    const q = new URLSearchParams();
    Object.entries(params).forEach(([k, v]) => {
      if (v !== undefined && v !== '') q.set(k, String(v));
    });
    return get<{ files: LogFileInfo[]; lines: string[] }>(`/logs?${q.toString()}`);
  },
};
