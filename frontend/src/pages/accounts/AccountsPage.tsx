import AddIcon from '@mui/icons-material/Add';
import DeleteIcon from '@mui/icons-material/Delete';
import EditIcon from '@mui/icons-material/Edit';
import PeopleIcon from '@mui/icons-material/People';
import PowerIcon from '@mui/icons-material/PowerSettingsNew';
import QrCode2Icon from '@mui/icons-material/QrCode2';
import RefreshIcon from '@mui/icons-material/Refresh';
import SearchIcon from '@mui/icons-material/Search';
import SyncIcon from '@mui/icons-material/Sync';
import {
  Alert,
  Avatar,
  Box,
  Button,
  Checkbox,
  Chip,
  CircularProgress,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  FormControlLabel,
  IconButton,
  InputAdornment,
  Stack,
  Tab,
  Tabs,
  TextField,
  Tooltip,
  Typography,
} from '@mui/material';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { accountsApi } from '../../api';
import { useDialog } from '../../components/DialogProvider';
import PageHeader from '../../components/PageHeader';
import QrLoginPanel from '../../components/QrLoginPanel';
import { EmptyBox, formatRelative, formatTime } from '../../components/StatsCard';
import { useToast } from '../../components/ToastProvider';
import type { AccountView } from '../../types/api';

interface FormState {
  id?: string;
  name: string;
  cookies: string;
  remark: string;
  enabled: boolean;
}

const emptyForm: FormState = { name: '', cookies: '', remark: '', enabled: true };

export default function AccountsPage() {
  const queryClient = useQueryClient();
  const dialog = useDialog();
  const toast = useToast();
  const [form, setForm] = useState<FormState | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [search, setSearch] = useState('');
  const [addTab, setAddTab] = useState<'qr' | 'manual'>('qr');

  const {
    data,
    isLoading,
    error: queryError,
    refetch,
    isFetching,
  } = useQuery({
    queryKey: ['accounts'],
    queryFn: () => accountsApi.list().then((r) => r.accounts),
  });

  const invalidate = () => {
    queryClient.invalidateQueries({ queryKey: ['accounts'] });
    queryClient.invalidateQueries({ queryKey: ['dashboard'] });
  };

  const saveMutation = useMutation({
    mutationFn: async (f: FormState) => {
      if (f.id) {
        await accountsApi.update(f.id, {
          name: f.name,
          remark: f.remark,
          enabled: f.enabled,
          ...(f.cookies.trim() ? { cookies: f.cookies } : {}),
        });
      } else {
        await accountsApi.create({
          name: f.name,
          cookies: f.cookies,
          remark: f.remark,
          enabled: f.enabled,
        });
      }
    },
    onSuccess: (_res, f) => {
      setForm(null);
      setError(null);
      toast(f.id ? '账号已更新' : '账号已创建');
      invalidate();
    },
    onError: (e) => setError(e instanceof Error ? e.message : '保存失败'),
  });

  const actionMutation = useMutation({
    mutationFn: async ({ kind, id }: { kind: string; id: string }) => {
      switch (kind) {
        case 'connect':
          return accountsApi.connect(id);
        case 'disconnect':
          return accountsApi.disconnect(id);
        case 'restart':
          return accountsApi.restart(id);
        case 'profile':
          return accountsApi.refreshProfile(id);
        case 'delete':
          return accountsApi.remove(id);
        default:
          throw new Error('unknown action');
      }
    },
    onSuccess: (_res, vars) => {
      setError(null);
      const label: Record<string, string> = {
        connect: '连接成功',
        disconnect: '已断开连接',
        restart: '已重启',
        profile: '账号资料已同步',
        delete: '账号已删除',
      };
      toast(label[vars.kind] || '操作成功');
      invalidate();
    },
    onError: (e) => {
      setError(e instanceof Error ? e.message : '操作失败');
      toast(e instanceof Error ? e.message : '操作失败', 'error');
      invalidate();
    },
  });

  const handleDelete = async (a: AccountView) => {
    const ok = await dialog.confirm(
      '确认删除',
      `确定删除账号「${a.name}」？其会话与规则也会被清除。`,
    );
    if (ok) actionMutation.mutate({ kind: 'delete', id: a.id });
  };

  const accounts = data || [];
  const filtered = accounts.filter((a) => {
    const kw = search.trim().toLowerCase();
    if (!kw) return true;
    return (
      a.name.toLowerCase().includes(kw) ||
      (a.platformUserId || '').toLowerCase().includes(kw) ||
      (a.nickname || '').toLowerCase().includes(kw) ||
      a.remark.toLowerCase().includes(kw)
    );
  });

  return (
    <Box>
      <PageHeader
        title="账号管理"
        actions={
          <>
            <Button
              variant="outlined"
              startIcon={<RefreshIcon />}
              onClick={() => void refetch()}
              disabled={isFetching}
            >
              刷新
            </Button>
            <Button
              variant="contained"
              startIcon={<AddIcon />}
              onClick={() => {
                setError(null);
                setAddTab('qr');
                setForm(emptyForm);
              }}
            >
              添加账号
            </Button>
          </>
        }
      />
      {error && (
        <Alert severity="error" sx={{ mb: 2 }} onClose={() => setError(null)}>
          {error}
        </Alert>
      )}
      {queryError && (
        <Alert severity="error" sx={{ mb: 2 }}>
          {(queryError as Error).message}
        </Alert>
      )}

      <TextField
        size="small"
        placeholder="搜索账号名称 / 平台用户 ID / 备注"
        value={search}
        onChange={(e) => setSearch(e.target.value)}
        sx={{ mb: 2, width: { xs: '100%', sm: 320 } }}
        slotProps={{
          input: {
            startAdornment: (
              <InputAdornment position="start">
                <SearchIcon fontSize="small" />
              </InputAdornment>
            ),
          },
        }}
      />

      {isLoading ? (
        <Box sx={{ display: 'flex', justifyContent: 'center', py: 8 }}>
          <CircularProgress />
        </Box>
      ) : accounts.length === 0 ? (
        <EmptyBox
          text="暂无账号"
          icon={<PeopleIcon />}
          action={
            <Button
              variant="contained"
              startIcon={<AddIcon />}
              onClick={() => {
                setError(null);
                setAddTab('qr');
                setForm(emptyForm);
              }}
            >
              添加账号
            </Button>
          }
        />
      ) : filtered.length === 0 ? (
        <EmptyBox text="没有匹配的账号" />
      ) : (
        <Stack spacing={2}>
          {filtered.map((a) => (
            <Box
              key={a.id}
              sx={{
                border: 1,
                borderColor: a.status.connected ? 'success.main' : 'divider',
                borderRadius: 2.5,
                p: 2,
                px: 2.25,
                display: 'flex',
                gap: 2,
                alignItems: 'center',
                flexWrap: 'wrap',
                bgcolor: 'background.paper',
                transition: 'border-color .15s ease',
              }}
            >
              <Avatar
                src={a.avatarUrl || undefined}
                sx={{
                  width: 42,
                  height: 42,
                  bgcolor: a.status.connected ? 'success.main' : 'action.selected',
                  fontSize: 16,
                }}
              >
                {(a.nickname || a.name || '?').slice(0, 1)}
              </Avatar>
              <Box sx={{ flex: 1, minWidth: 240 }}>
                <Stack direction="row" spacing={1} alignItems="center" flexWrap="wrap">
                  <Typography sx={{ fontWeight: 700, fontSize: 15 }}>{a.name}</Typography>
                  <Chip
                    size="small"
                    color={a.status.connected ? 'success' : 'default'}
                    label={a.status.connected ? '已连接' : '未连接'}
                  />
                  {a.hasCookies ? (
                    <Chip size="small" color="info" variant="outlined" label="Cookie 已配置" />
                  ) : (
                    <Chip size="small" color="warning" label="缺少 Cookie" />
                  )}
                  {!a.enabled && <Chip size="small" label="禁用" />}
                </Stack>
                <Typography variant="body2" color="text.secondary" sx={{ mt: 0.35 }}>
                  平台用户：{a.platformUserId || '-'} · 平台昵称：{a.nickname || '-'} · 备注：
                  {a.remark || '无'}
                </Typography>
                <Typography variant="caption" color="text.secondary">
                  最近心跳：{formatRelative(a.status.lastHeartbeatAt)}（
                  {formatTime(a.status.lastHeartbeatAt)}） · 最近 Token 刷新：
                  {formatRelative(a.status.lastTokenRefreshAt)}
                </Typography>
                {a.status.lastError && (
                  <Typography variant="caption" color="error" display="block" sx={{ mt: 0.5 }}>
                    错误：{a.status.lastError}
                  </Typography>
                )}
              </Box>
              <Stack direction="row" spacing={0.5} alignItems="center">
                <Button
                  size="small"
                  variant={a.status.connected ? 'outlined' : 'contained'}
                  color={a.status.connected ? 'inherit' : 'primary'}
                  startIcon={<PowerIcon />}
                  disabled={actionMutation.isPending}
                  onClick={() =>
                    actionMutation.mutate({
                      kind: a.status.connected ? 'disconnect' : 'connect',
                      id: a.id,
                    })
                  }
                  sx={{ minWidth: 78 }}
                >
                  {a.status.connected ? '断开' : '连接'}
                </Button>
                <Tooltip title="重启连接">
                  <span>
                    <IconButton
                      size="small"
                      disabled={actionMutation.isPending}
                      onClick={() => actionMutation.mutate({ kind: 'restart', id: a.id })}
                    >
                      <RefreshIcon fontSize="small" />
                    </IconButton>
                  </span>
                </Tooltip>
                <Tooltip title="同步昵称与头像">
                  <span>
                    <IconButton
                      size="small"
                      disabled={actionMutation.isPending}
                      onClick={() => actionMutation.mutate({ kind: 'profile', id: a.id })}
                    >
                      <SyncIcon fontSize="small" />
                    </IconButton>
                  </span>
                </Tooltip>
                <Tooltip title="编辑">
                  <IconButton
                    size="small"
                    onClick={() => {
                      setError(null);
                      setForm({
                        id: a.id,
                        name: a.name,
                        cookies: '',
                        remark: a.remark,
                        enabled: a.enabled,
                      });
                    }}
                  >
                    <EditIcon fontSize="small" />
                  </IconButton>
                </Tooltip>
                <Tooltip title="删除">
                  <IconButton size="small" color="error" onClick={() => void handleDelete(a)}>
                    <DeleteIcon fontSize="small" />
                  </IconButton>
                </Tooltip>
              </Stack>
            </Box>
          ))}
        </Stack>
      )}

      <Dialog open={Boolean(form)} onClose={() => setForm(null)} maxWidth="sm" fullWidth>
        <DialogTitle>{form?.id ? '编辑账号' : '添加账号'}</DialogTitle>
        <DialogContent>
          {form && !form.id && (
            <Tabs
              value={addTab}
              onChange={(_, v: 'qr' | 'manual') => setAddTab(v)}
              sx={{ mb: 2, borderBottom: 1, borderColor: 'divider' }}
            >
              <Tab value="qr" icon={<QrCode2Icon />} iconPosition="start" label="二维码登录" />
              <Tab value="manual" label="手动填写 Cookie" />
            </Tabs>
          )}
          {error && (form?.id || addTab === 'manual') && (
            <Alert severity="error" sx={{ mb: 1 }}>
              {error}
            </Alert>
          )}
          {form && !form.id && addTab === 'qr' ? (
            <QrLoginPanel
              name={form.name}
              onNameChange={(v) => setForm({ ...form, name: v })}
              onSuccess={(account) => {
                setForm(null);
                toast('登录成功，账号已添加');
                invalidate();
                void accountsApi
                  .connect(account.id)
                  .then(() => {
                    toast('账号已自动连接');
                    invalidate();
                  })
                  .catch((e) => {
                    toast(
                      e instanceof Error ? e.message : '账号已添加，但自动连接失败，请手动连接',
                      'warning',
                    );
                    invalidate();
                  });
              }}
            />
          ) : form ? (
            <Stack spacing={2} sx={{ mt: 1 }}>
              <TextField
                label="账号名称"
                size="small"
                required
                placeholder="例如：主号 / 客服号"
                value={form.name}
                onChange={(e) => setForm({ ...form, name: e.target.value })}
              />
              <TextField
                label={form.id ? 'Cookie（留空则不修改）' : 'Cookie（需包含 unb 字段）'}
                multiline
                minRows={4}
                placeholder="unb=...; _m_h5_tk=...; cookie2=..."
                helperText="从浏览器已登录的闲鱼页面复制完整 Cookie 头，必须包含 unb"
                value={form.cookies}
                onChange={(e) => setForm({ ...form, cookies: e.target.value })}
              />
              <TextField
                label="备注"
                size="small"
                value={form.remark}
                onChange={(e) => setForm({ ...form, remark: e.target.value })}
              />
              <FormControlLabel
                control={
                  <Checkbox
                    checked={form.enabled}
                    onChange={(e) => setForm({ ...form, enabled: e.target.checked })}
                  />
                }
                label="启用（服务启动时自动连接，且允许定时 Token 刷新）"
              />
            </Stack>
          ) : null}
        </DialogContent>
        <DialogActions sx={{ px: 3, pb: 2.5 }}>
          <Button onClick={() => setForm(null)}>取消</Button>
          {(form?.id || addTab === 'manual') && (
            <Button
              variant="contained"
              disabled={saveMutation.isPending}
              onClick={() => form && saveMutation.mutate(form)}
            >
              保存
            </Button>
          )}
        </DialogActions>
      </Dialog>
    </Box>
  );
}
