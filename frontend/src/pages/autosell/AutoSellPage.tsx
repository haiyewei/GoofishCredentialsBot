import AddIcon from '@mui/icons-material/Add';
import DeleteIcon from '@mui/icons-material/Delete';
import EditIcon from '@mui/icons-material/Edit';
import InventoryIcon from '@mui/icons-material/Inventory';
import LocalShippingIcon from '@mui/icons-material/LocalShipping';
import ReceiptIcon from '@mui/icons-material/Receipt';
import {
  Alert,
  Box,
  Button,
  Card,
  CardContent,
  Checkbox,
  Chip,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  FormControl,
  FormControlLabel,
  IconButton,
  InputLabel,
  MenuItem,
  Select,
  Stack,
  Switch,
  Table,
  TableBody,
  TableCell,
  TableContainer,
  TableHead,
  TableRow,
  TextField,
  Typography,
  useMediaQuery,
  useTheme,
} from '@mui/material';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { accountsApi, autoSellApi, workflowsApi } from '../../api';
import { useDialog } from '../../components/DialogProvider';
import PageHeader from '../../components/PageHeader';
import { EmptyBox, formatTime } from '../../components/StatsCard';
import StockManager from '../../components/StockManager';
import { useToast } from '../../components/ToastProvider';
import type { ApiConfig, AutoSellRule } from '../../types/api';

interface FormState {
  id?: number;
  accountId: string;
  name: string;
  enabled: boolean;
  priority: number;
  itemId: string;
  triggerOn: 'paid' | 'confirmed';
  deliveryType: 'fixed' | 'stock' | 'api';
  deliveryContent: string;
  apiConfigText: string;
  workflowId: string;
}

const emptyForm: FormState = {
  accountId: '',
  name: '',
  enabled: true,
  priority: 100,
  itemId: '',
  triggerOn: 'paid',
  deliveryType: 'fixed',
  deliveryContent: '',
  apiConfigText: '',
  workflowId: '',
};

export default function AutoSellPage() {
  const theme = useTheme();
  const isMobile = useMediaQuery(theme.breakpoints.down('md'));
  const qc = useQueryClient();
  const dialog = useDialog();
  const toast = useToast();
  const [form, setForm] = useState<FormState | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [stockRule, setStockRule] = useState<AutoSellRule | null>(null);
  const [logsOpen, setLogsOpen] = useState(false);

  const rules = useQuery({
    queryKey: ['autosell'],
    queryFn: () => autoSellApi.list().then((r) => r.rules),
  });
  const accounts = useQuery({
    queryKey: ['accounts'],
    queryFn: () => accountsApi.list().then((r) => r.accounts),
  });
  const workflows = useQuery({
    queryKey: ['workflows'],
    queryFn: () => workflowsApi.list().then((r) => r.workflows),
  });
  const logsQuery = useQuery({
    queryKey: ['delivery-logs'],
    queryFn: () => autoSellApi.logs(100).then((r) => r.logs),
    enabled: logsOpen,
  });

  const save = useMutation({
    mutationFn: async (f: FormState) => {
      let apiConfig: ApiConfig | undefined;
      if (f.apiConfigText.trim()) {
        try {
          apiConfig = JSON.parse(f.apiConfigText) as ApiConfig;
        } catch {
          throw new Error('API 配置不是合法 JSON');
        }
      }
      const payload = {
        accountId: f.accountId || null,
        name: f.name,
        enabled: f.enabled,
        priority: f.priority,
        itemId: f.itemId || null,
        triggerOn: f.triggerOn,
        deliveryType: f.deliveryType,
        deliveryContent: f.deliveryContent || null,
        apiConfig: apiConfig ?? null,
        workflowId: f.workflowId ? Number(f.workflowId) : null,
      };
      if (f.id) return autoSellApi.update(f.id, payload);
      return autoSellApi.create(payload);
    },
    onSuccess: () => {
      setForm(null);
      setError(null);
      toast('自动发货规则已保存');
      qc.invalidateQueries({ queryKey: ['autosell'] });
    },
    onError: (e) => setError(e instanceof Error ? e.message : '保存失败'),
  });

  const remove = useMutation({
    mutationFn: (id: number) => autoSellApi.remove(id),
    onSuccess: () => {
      toast('规则已删除');
      qc.invalidateQueries({ queryKey: ['autosell'] });
    },
    onError: (e) => setError(e instanceof Error ? e.message : '删除失败'),
  });

  const toggle = useMutation({
    mutationFn: ({ id, enabled }: { id: number; enabled: boolean }) =>
      autoSellApi.update(id, { enabled }),
    onSuccess: () => {
      toast('规则状态已更新');
      qc.invalidateQueries({ queryKey: ['autosell'] });
    },
    onError: (e) => setError(e instanceof Error ? e.message : '更新失败'),
  });

  const accountName = (id?: string | null) =>
    id ? accounts.data?.find((a) => a.id === id)?.name || id : '所有账号';
  const deliveryTypeLabel = (t: string) =>
    t === 'fixed' ? '固定内容' : t === 'stock' ? '库存卡密' : 'API 取货';
  const triggerLabel = (t: string) => (t === 'paid' ? '已付款 / 待发货' : '已确认收货');
  const workflowName = (id?: number | null) =>
    id ? workflows.data?.find((w) => w.id === id)?.name || `#${id}` : '默认';

  const openEdit = (r: AutoSellRule) => {
    setError(null);
    setForm({
      id: r.id,
      accountId: r.accountId || '',
      name: r.name,
      enabled: r.enabled,
      priority: r.priority,
      itemId: r.itemId || '',
      triggerOn: r.triggerOn,
      deliveryType: r.deliveryType,
      deliveryContent: r.deliveryContent || '',
      apiConfigText: r.apiConfig ? JSON.stringify(r.apiConfig, null, 2) : '',
      workflowId: r.workflowId ? String(r.workflowId) : '',
    });
  };

  const onDeleteRule = async (r: AutoSellRule) => {
    if (await dialog.confirm('确认删除', `删除规则「${r.name}」？`)) {
      remove.mutate(r.id);
    }
  };

  return (
    <Box>
      <PageHeader
        title="自动发货"
        actions={
          <>
            <Button
              variant="outlined"
              startIcon={<ReceiptIcon />}
              onClick={() => setLogsOpen(true)}
            >
              发货日志
            </Button>
            <Button
              variant="contained"
              startIcon={<AddIcon />}
              onClick={() => {
                setError(null);
                setForm(emptyForm);
              }}
            >
              新建规则
            </Button>
          </>
        }
      />
      {error && (
        <Alert severity="error" sx={{ mb: 2 }} onClose={() => setError(null)}>
          {error}
        </Alert>
      )}

      {!rules.data?.length ? (
        <Card>
          <EmptyBox text="暂无自动发货规则" icon={<LocalShippingIcon />} />
        </Card>
      ) : isMobile ? (
        <Stack spacing={2}>
          {(rules.data || []).map((r) => (
            <Card key={r.id}>
              <CardContent sx={{ p: 1.75, display: 'flex', flexDirection: 'column', gap: 1 }}>
                <Stack direction="row" justifyContent="space-between" alignItems="center" gap={1}>
                  <Typography variant="subtitle2" sx={{ fontWeight: 700 }} noWrap>
                    {r.name}
                  </Typography>
                  <Switch
                    size="small"
                    checked={r.enabled}
                    onChange={(e) => toggle.mutate({ id: r.id, enabled: e.target.checked })}
                    inputProps={{ 'aria-label': '启用规则' }}
                  />
                </Stack>
                <Stack direction="row" spacing={0.75} flexWrap="wrap" rowGap={0.75}>
                  <Chip
                    size="small"
                    color="info"
                    variant="outlined"
                    label={deliveryTypeLabel(r.deliveryType)}
                  />
                  <Chip size="small" variant="outlined" label={triggerLabel(r.triggerOn)} />
                  <Chip
                    size="small"
                    variant="outlined"
                    label={`账号：${accountName(r.accountId)}`}
                  />
                  {r.deliveryType === 'stock' && r.stockStats && (
                    <Chip
                      size="small"
                      color={r.stockStats.available > 0 ? 'success' : 'warning'}
                      label={`库存 ${r.stockStats.available}/${r.stockStats.total}`}
                    />
                  )}
                </Stack>
                <Typography variant="caption" color="text.secondary">
                  商品：{r.itemId || '全部商品'} · 工作流：{workflowName(r.workflowId)} · 优先级：
                  {r.priority}
                </Typography>
                <Stack direction="row" justifyContent="flex-end" alignItems="center" spacing={0.5}>
                  {r.deliveryType === 'stock' && (
                    <Button
                      size="small"
                      variant="outlined"
                      startIcon={<InventoryIcon />}
                      onClick={() => setStockRule(r)}
                    >
                      卡密
                    </Button>
                  )}
                  <Button size="small" startIcon={<EditIcon />} onClick={() => openEdit(r)}>
                    编辑
                  </Button>
                  <Button
                    size="small"
                    color="error"
                    startIcon={<DeleteIcon />}
                    onClick={() => void onDeleteRule(r)}
                  >
                    删除
                  </Button>
                </Stack>
              </CardContent>
            </Card>
          ))}
        </Stack>
      ) : (
        <Card sx={{ overflow: 'hidden' }}>
          <TableContainer sx={{ overflowX: 'auto' }}>
            <Table size="small">
              <TableHead>
                <TableRow>
                  <TableCell>名称</TableCell>
                  <TableCell>账号/商品</TableCell>
                  <TableCell>触发时机</TableCell>
                  <TableCell>发货方式</TableCell>
                  <TableCell>库存</TableCell>
                  <TableCell>工作流</TableCell>
                  <TableCell>状态</TableCell>
                  <TableCell>操作</TableCell>
                </TableRow>
              </TableHead>
              <TableBody>
                {rules.data?.map((r) => (
                  <TableRow key={r.id}>
                    <TableCell sx={{ fontWeight: 600 }}>{r.name}</TableCell>
                    <TableCell>
                      {r.accountId
                        ? accounts.data?.find((a) => a.id === r.accountId)?.name || r.accountId
                        : '所有账号'}
                      <br />
                      <Typography variant="caption" color="text.secondary">
                        商品: {r.itemId || '全部'}
                      </Typography>
                    </TableCell>
                    <TableCell>{triggerLabel(r.triggerOn)}</TableCell>
                    <TableCell>{deliveryTypeLabel(r.deliveryType)}</TableCell>
                    <TableCell>
                      {r.deliveryType === 'stock' && r.stockStats
                        ? `${r.stockStats.available}/${r.stockStats.total}`
                        : '-'}
                    </TableCell>
                    <TableCell>
                      {r.workflowId
                        ? workflows.data?.find((w) => w.id === r.workflowId)?.name ||
                          `#${r.workflowId}`
                        : '默认'}
                    </TableCell>
                    <TableCell>
                      <Switch
                        size="small"
                        checked={r.enabled}
                        onChange={(e) => toggle.mutate({ id: r.id, enabled: e.target.checked })}
                        inputProps={{ 'aria-label': '启用规则' }}
                      />
                    </TableCell>
                    <TableCell>
                      {r.deliveryType === 'stock' && (
                        <Button
                          size="small"
                          variant="outlined"
                          startIcon={<InventoryIcon />}
                          onClick={() => setStockRule(r)}
                          sx={{ mr: 0.5 }}
                        >
                          卡密
                        </Button>
                      )}
                      <IconButton size="small" title="编辑" onClick={() => openEdit(r)}>
                        <EditIcon fontSize="small" />
                      </IconButton>
                      <IconButton
                        size="small"
                        color="error"
                        title="删除"
                        onClick={() => void onDeleteRule(r)}
                      >
                        <DeleteIcon fontSize="small" />
                      </IconButton>
                    </TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </TableContainer>
        </Card>
      )}

      <Dialog open={Boolean(form)} onClose={() => setForm(null)} maxWidth="sm" fullWidth>
        <DialogTitle>{form?.id ? '编辑自动发货规则' : '新建自动发货规则'}</DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ mt: 1 }}>
            <TextField
              label="规则名称"
              size="small"
              value={form?.name || ''}
              onChange={(e) => form && setForm({ ...form, name: e.target.value })}
            />
            <FormControl size="small" fullWidth>
              <InputLabel>适用账号</InputLabel>
              <Select
                label="适用账号"
                value={form?.accountId || ''}
                onChange={(e) => form && setForm({ ...form, accountId: e.target.value })}
              >
                <MenuItem value="">所有账号</MenuItem>
                {accounts.data?.map((a) => (
                  <MenuItem key={a.id} value={a.id}>
                    {a.name}
                  </MenuItem>
                ))}
              </Select>
            </FormControl>
            <TextField
              label="商品 ID（留空匹配所有商品）"
              size="small"
              value={form?.itemId || ''}
              onChange={(e) => form && setForm({ ...form, itemId: e.target.value })}
            />
            <Stack direction={{ xs: 'column', sm: 'row' }} spacing={2}>
              <FormControl size="small" fullWidth>
                <InputLabel>触发时机</InputLabel>
                <Select
                  label="触发时机"
                  value={form?.triggerOn || 'paid'}
                  onChange={(e) =>
                    form && setForm({ ...form, triggerOn: e.target.value as 'paid' | 'confirmed' })
                  }
                >
                  <MenuItem value="paid">已付款 / 待发货</MenuItem>
                  <MenuItem value="confirmed">已确认收货</MenuItem>
                </Select>
              </FormControl>
              <FormControl size="small" fullWidth>
                <InputLabel>发货方式</InputLabel>
                <Select
                  label="发货方式"
                  value={form?.deliveryType || 'fixed'}
                  onChange={(e) =>
                    form &&
                    setForm({
                      ...form,
                      deliveryType: e.target.value as AutoSellRule['deliveryType'],
                    })
                  }
                >
                  <MenuItem value="fixed">固定内容</MenuItem>
                  <MenuItem value="stock">库存卡密</MenuItem>
                  <MenuItem value="api">API 取货</MenuItem>
                </Select>
              </FormControl>
            </Stack>
            {form?.deliveryType === 'fixed' && (
              <TextField
                label="固定发货内容"
                size="small"
                multiline
                minRows={2}
                value={form.deliveryContent}
                onChange={(e) => setForm({ ...form, deliveryContent: e.target.value })}
              />
            )}
            {form?.deliveryType === 'api' && (
              <TextField
                label="API 配置 JSON"
                multiline
                minRows={5}
                placeholder='{"url":"https://.../{{orderId}}","method":"POST","headers":{},"body":"{}","responseField":"data.code"}'
                value={form.apiConfigText}
                onChange={(e) => setForm({ ...form, apiConfigText: e.target.value })}
              />
            )}
            <FormControl size="small" fullWidth>
              <InputLabel>绑定工作流</InputLabel>
              <Select
                label="绑定工作流"
                value={form?.workflowId || ''}
                onChange={(e) => form && setForm({ ...form, workflowId: e.target.value })}
              >
                <MenuItem value="">不绑定（执行默认流程）</MenuItem>
                {workflows.data?.map((w) => (
                  <MenuItem key={w.id} value={String(w.id)}>
                    {w.name}
                  </MenuItem>
                ))}
              </Select>
            </FormControl>
            <TextField
              label="优先级（越小越优先）"
              size="small"
              type="number"
              value={form?.priority ?? 100}
              onChange={(e) => form && setForm({ ...form, priority: Number(e.target.value) || 0 })}
            />
            <FormControlLabel
              control={
                <Checkbox
                  checked={form?.enabled ?? true}
                  onChange={(e) => form && setForm({ ...form, enabled: e.target.checked })}
                />
              }
              label="启用"
            />
          </Stack>
        </DialogContent>
        <DialogActions>
          <Button onClick={() => setForm(null)}>取消</Button>
          <Button
            variant="contained"
            disabled={save.isPending}
            onClick={() => form && save.mutate(form)}
          >
            保存
          </Button>
        </DialogActions>
      </Dialog>

      <Dialog open={Boolean(stockRule)} onClose={() => setStockRule(null)} maxWidth="sm" fullWidth>
        <DialogTitle>卡密库存管理 · {stockRule?.name}</DialogTitle>
        <DialogContent>
          {stockRule && (
            <StockManager
              rule={stockRule}
              onChanged={() => qc.invalidateQueries({ queryKey: ['autosell'] })}
            />
          )}
        </DialogContent>
        <DialogActions>
          <Button onClick={() => setStockRule(null)}>关闭</Button>
        </DialogActions>
      </Dialog>

      <Dialog open={logsOpen} onClose={() => setLogsOpen(false)} maxWidth="md" fullWidth>
        <DialogTitle>发货日志</DialogTitle>
        <DialogContent>
          {logsQuery.isLoading && <Typography>加载中...</Typography>}
          {logsQuery.data?.map((log) => (
            <Box key={log.id} sx={{ py: 1, borderBottom: 1, borderColor: 'divider' }}>
              <Stack direction="row" spacing={1} alignItems="center" flexWrap="wrap">
                <Chip
                  size="small"
                  color={log.status === 'success' ? 'success' : 'error'}
                  label={log.status}
                />
                <Typography variant="body2">{log.orderId || '-'}</Typography>
                <Typography variant="caption" color="text.secondary">
                  {formatTime(log.createdAt)}
                </Typography>
              </Stack>
              {log.errorMessage && (
                <Typography variant="body2" color="error">
                  {log.errorMessage}
                </Typography>
              )}
              {log.contentSnapshot && (
                <Typography
                  variant="caption"
                  color="text.secondary"
                  sx={{ wordBreak: 'break-all' }}
                >
                  内容：{log.contentSnapshot}
                </Typography>
              )}
            </Box>
          ))}
          {logsQuery.data?.length === 0 && (
            <Typography variant="body2" color="text.secondary">
              暂无发货日志
            </Typography>
          )}
        </DialogContent>
        <DialogActions>
          <Button onClick={() => setLogsOpen(false)}>关闭</Button>
        </DialogActions>
      </Dialog>
    </Box>
  );
}
