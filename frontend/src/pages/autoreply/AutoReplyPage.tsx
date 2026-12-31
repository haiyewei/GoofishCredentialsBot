import AddIcon from '@mui/icons-material/Add';
import DeleteIcon from '@mui/icons-material/Delete';
import EditIcon from '@mui/icons-material/Edit';
import SmartToyIcon from '@mui/icons-material/SmartToy';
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
import { accountsApi, autoReplyApi } from '../../api';
import { useDialog } from '../../components/DialogProvider';
import PageHeader from '../../components/PageHeader';
import { EmptyBox } from '../../components/StatsCard';
import { useToast } from '../../components/ToastProvider';
import type { AutoReplyRule } from '../../types/api';

interface FormState {
  id?: number;
  accountId: string;
  name: string;
  enabled: boolean;
  priority: number;
  matchType: AutoReplyRule['matchType'];
  matchPattern: string;
  replyContent: string;
  excludeMatch: boolean;
}

const emptyForm: FormState = {
  accountId: '',
  name: '',
  enabled: true,
  priority: 100,
  matchType: 'contains',
  matchPattern: '',
  replyContent: '',
  excludeMatch: false,
};

const MATCH_LABEL: Record<string, string> = {
  exact: '精确匹配',
  contains: '包含关键词',
  regex: '正则表达式',
  ai: 'AI 回复',
};

export default function AutoReplyPage() {
  const theme = useTheme();
  const isMobile = useMediaQuery(theme.breakpoints.down('md'));
  const qc = useQueryClient();
  const dialog = useDialog();
  const toast = useToast();
  const [form, setForm] = useState<FormState | null>(null);
  const [error, setError] = useState<string | null>(null);

  const rules = useQuery({
    queryKey: ['autoreply'],
    queryFn: () => autoReplyApi.list().then((r) => r.rules),
  });
  const accounts = useQuery({
    queryKey: ['accounts'],
    queryFn: () => accountsApi.list().then((r) => r.accounts),
  });

  const save = useMutation({
    mutationFn: async (f: FormState) => {
      const payload = {
        accountId: f.accountId || null,
        name: f.name,
        enabled: f.enabled,
        priority: f.priority,
        matchType: f.matchType,
        matchPattern: f.matchPattern,
        replyContent: f.replyContent || null,
        excludeMatch: f.excludeMatch,
      };
      if (f.id) return autoReplyApi.update(f.id, payload);
      return autoReplyApi.create(payload);
    },
    onSuccess: () => {
      setForm(null);
      setError(null);
      toast('回复规则已保存');
      qc.invalidateQueries({ queryKey: ['autoreply'] });
    },
    onError: (e) => setError(e instanceof Error ? e.message : '保存失败'),
  });

  const remove = useMutation({
    mutationFn: (id: number) => autoReplyApi.remove(id),
    onSuccess: () => {
      toast('规则已删除');
      qc.invalidateQueries({ queryKey: ['autoreply'] });
    },
    onError: (e) => setError(e instanceof Error ? e.message : '删除失败'),
  });

  const toggle = useMutation({
    mutationFn: ({ id, enabled }: { id: number; enabled: boolean }) =>
      autoReplyApi.update(id, { enabled }),
    onSuccess: () => {
      toast('规则状态已更新');
      qc.invalidateQueries({ queryKey: ['autoreply'] });
    },
    onError: (e) => setError(e instanceof Error ? e.message : '更新失败'),
  });

  const accountName = (id?: string | null) =>
    id ? accounts.data?.find((a) => a.id === id)?.name || id : '所有账号';

  const openEdit = (r: AutoReplyRule) => {
    setError(null);
    setForm({
      id: r.id,
      accountId: r.accountId || '',
      name: r.name,
      enabled: r.enabled,
      priority: r.priority,
      matchType: r.matchType,
      matchPattern: r.matchPattern,
      replyContent: r.replyContent || '',
      excludeMatch: r.excludeMatch,
    });
  };

  const onDelete = async (r: AutoReplyRule) => {
    if (await dialog.confirm('确认删除', `删除规则「${r.name}」？`)) {
      remove.mutate(r.id);
    }
  };

  const list = rules.data || [];

  return (
    <Box>
      <PageHeader
        title="自动回复"
        actions={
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
        }
      />
      {error && (
        <Alert severity="error" sx={{ mb: 2 }} onClose={() => setError(null)}>
          {error}
        </Alert>
      )}
      {rules.isError && <Alert severity="error">{(rules.error as Error).message}</Alert>}

      {!list.length ? (
        <Card>
          <EmptyBox text="暂无回复规则" icon={<SmartToyIcon />} />
        </Card>
      ) : isMobile ? (
        <Stack spacing={2}>
          {list.map((r) => (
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
                  <Chip size="small" label={MATCH_LABEL[r.matchType] || r.matchType} />
                  {r.excludeMatch && <Chip size="small" color="warning" label="兜底" />}
                  <Chip size="small" variant="outlined" label={accountName(r.accountId)} />
                  <Chip size="small" variant="outlined" label={`优先级 ${r.priority}`} />
                </Stack>
                {r.matchPattern && (
                  <Typography
                    variant="caption"
                    color="text.secondary"
                    sx={{ wordBreak: 'break-all' }}
                  >
                    匹配模式：{r.matchPattern}
                  </Typography>
                )}
                {r.replyContent && (
                  <Box sx={{ p: 1, borderRadius: 1.5, bgcolor: 'action.hover' }}>
                    <Typography variant="body2" sx={{ wordBreak: 'break-word' }}>
                      {r.replyContent}
                    </Typography>
                  </Box>
                )}
                <Stack direction="row" justifyContent="flex-end" spacing={0.5}>
                  <Button size="small" startIcon={<EditIcon />} onClick={() => openEdit(r)}>
                    编辑
                  </Button>
                  <Button
                    size="small"
                    color="error"
                    startIcon={<DeleteIcon />}
                    onClick={() => void onDelete(r)}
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
                  <TableCell>账号</TableCell>
                  <TableCell>类型</TableCell>
                  <TableCell>匹配模式</TableCell>
                  <TableCell>回复 / 提示词</TableCell>
                  <TableCell>优先级</TableCell>
                  <TableCell>状态</TableCell>
                  <TableCell align="right">操作</TableCell>
                </TableRow>
              </TableHead>
              <TableBody>
                {list.map((r) => (
                  <TableRow key={r.id} hover>
                    <TableCell sx={{ fontWeight: 600 }}>{r.name}</TableCell>
                    <TableCell>{accountName(r.accountId)}</TableCell>
                    <TableCell>
                      <Stack direction="row" spacing={0.5} alignItems="center">
                        <Chip size="small" label={MATCH_LABEL[r.matchType] || r.matchType} />
                        {r.excludeMatch && <Chip size="small" color="warning" label="兜底" />}
                      </Stack>
                    </TableCell>
                    <TableCell sx={{ maxWidth: 180, wordBreak: 'break-all' }}>
                      {r.matchPattern || '-'}
                    </TableCell>
                    <TableCell sx={{ maxWidth: 260, wordBreak: 'break-all' }}>
                      {r.replyContent || '-'}
                    </TableCell>
                    <TableCell>{r.priority}</TableCell>
                    <TableCell>
                      <Switch
                        size="small"
                        checked={r.enabled}
                        onChange={(e) => toggle.mutate({ id: r.id, enabled: e.target.checked })}
                        inputProps={{ 'aria-label': '启用规则' }}
                      />
                    </TableCell>
                    <TableCell align="right">
                      <IconButton size="small" onClick={() => openEdit(r)}>
                        <EditIcon fontSize="small" />
                      </IconButton>
                      <IconButton size="small" color="error" onClick={() => void onDelete(r)}>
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
        <DialogTitle>{form?.id ? '编辑规则' : '新建规则'}</DialogTitle>
        <DialogContent>
          {error && (
            <Alert severity="error" sx={{ mb: 1 }}>
              {error}
            </Alert>
          )}
          {form && (
            <Stack spacing={2} sx={{ mt: 1 }}>
              <TextField
                label="规则名称"
                size="small"
                required
                value={form.name}
                onChange={(e) => setForm({ ...form, name: e.target.value })}
              />
              <FormControl size="small" fullWidth>
                <InputLabel>适用账号</InputLabel>
                <Select
                  label="适用账号"
                  value={form.accountId}
                  onChange={(e) => setForm({ ...form, accountId: e.target.value })}
                >
                  <MenuItem value="">所有账号</MenuItem>
                  {accounts.data?.map((a) => (
                    <MenuItem key={a.id} value={a.id}>
                      {a.name}
                    </MenuItem>
                  ))}
                </Select>
              </FormControl>
              <FormControl size="small" fullWidth>
                <InputLabel>匹配类型</InputLabel>
                <Select
                  label="匹配类型"
                  value={form.matchType}
                  onChange={(e) =>
                    setForm({ ...form, matchType: e.target.value as AutoReplyRule['matchType'] })
                  }
                >
                  {Object.entries(MATCH_LABEL).map(([v, l]) => (
                    <MenuItem key={v} value={v}>
                      {l}
                    </MenuItem>
                  ))}
                </Select>
              </FormControl>
              <TextField
                label={
                  form.matchType === 'ai' ? '触发关键词（逗号分隔，空或 * 匹配全部）' : '匹配模式'
                }
                size="small"
                value={form.matchPattern}
                onChange={(e) => setForm({ ...form, matchPattern: e.target.value })}
              />
              <TextField
                label={form.matchType === 'ai' ? 'AI 提示词（留空使用全局提示词）' : '回复内容'}
                multiline
                minRows={3}
                value={form.replyContent}
                onChange={(e) => setForm({ ...form, replyContent: e.target.value })}
              />
              <TextField
                label="优先级（越小越先匹配）"
                size="small"
                type="number"
                value={form.priority}
                onChange={(e) => setForm({ ...form, priority: Number(e.target.value) || 0 })}
              />
              <FormControlLabel
                control={
                  <Checkbox
                    checked={form.enabled}
                    onChange={(e) => setForm({ ...form, enabled: e.target.checked })}
                  />
                }
                label="启用"
              />
              <FormControlLabel
                control={
                  <Checkbox
                    checked={form.excludeMatch}
                    onChange={(e) => setForm({ ...form, excludeMatch: e.target.checked })}
                  />
                }
                label="兜底规则（普通规则均未命中时回复）"
              />
            </Stack>
          )}
        </DialogContent>
        <DialogActions sx={{ px: 3, pb: 2.5 }}>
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
    </Box>
  );
}
