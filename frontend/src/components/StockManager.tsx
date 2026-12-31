import AddIcon from '@mui/icons-material/Add';
import ContentCopyIcon from '@mui/icons-material/ContentCopy';
import DeleteOutlineIcon from '@mui/icons-material/DeleteOutline';
import UploadFileIcon from '@mui/icons-material/UploadFile';
import {
  Alert,
  Box,
  Button,
  Chip,
  Divider,
  IconButton,
  Stack,
  TextField,
  ToggleButton,
  ToggleButtonGroup,
  Tooltip,
  Typography,
} from '@mui/material';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useRef, useState } from 'react';
import { autoSellApi } from '../api';
import type { AutoSellRule } from '../types/api';
import { useDialog } from './DialogProvider';
import { formatTime } from './StatsCard';
import { useToast } from './ToastProvider';

interface Props {
  rule: AutoSellRule;
  onChanged?: () => void;
}

export default function StockManager({ rule, onChanged }: Props) {
  const qc = useQueryClient();
  const dialog = useDialog();
  const toast = useToast();
  const fileInputRef = useRef<HTMLInputElement>(null);
  const [text, setText] = useState('');
  const [filter, setFilter] = useState<'' | 'available' | 'used'>('');
  const [error, setError] = useState<string | null>(null);

  const stockQuery = useQuery({
    queryKey: ['stock', rule.id, filter],
    queryFn: () => autoSellApi.stock(rule.id, filter || undefined),
  });

  const invalidate = () => {
    qc.invalidateQueries({ queryKey: ['stock', rule.id] });
    qc.invalidateQueries({ queryKey: ['autosell'] });
    onChanged?.();
  };

  const addMutation = useMutation({
    mutationFn: (contents: string) => autoSellApi.addStock(rule.id, contents),
    onSuccess: (res) => {
      setText('');
      setError(null);
      toast(`已添加 ${res.added} 条卡密`);
      invalidate();
    },
    onError: (e) => {
      const msg = e instanceof Error ? e.message : '添加卡密失败';
      setError(msg);
      toast(msg, 'error');
    },
  });

  const deleteMutation = useMutation({
    mutationFn: (id: number) => autoSellApi.removeStock(id),
    onSuccess: () => {
      toast('卡密已删除');
      invalidate();
    },
    onError: (e) => {
      const msg = e instanceof Error ? e.message : '删除失败';
      setError(msg);
      toast(msg, 'error');
    },
  });

  const clearMutation = useMutation({
    mutationFn: (onlyUsed: boolean) => autoSellApi.clearStock(rule.id, onlyUsed),
    onSuccess: (res, onlyUsed) => {
      toast(`已清空 ${res.cleared} 条${onlyUsed ? '已使用' : ''}卡密`);
      invalidate();
    },
    onError: (e) => {
      const msg = e instanceof Error ? e.message : '清空失败';
      setError(msg);
      toast(msg, 'error');
    },
  });

  const pendingCount = text
    .split('\n')
    .map((s) => s.trim())
    .filter(Boolean).length;

  const onFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      const content = typeof reader.result === 'string' ? reader.result : '';
      setText((prev) => (prev.trim() ? `${prev.trimEnd()}\n${content}` : content));
    };
    reader.readAsText(file, 'utf-8');
    e.target.value = '';
  };

  const copyContent = (content: string) => {
    if (navigator.clipboard?.writeText) {
      void navigator.clipboard
        .writeText(content)
        .then(() => toast('卡密已复制'))
        .catch(() => toast('复制失败', 'error'));
    } else {
      toast('当前浏览器不支持自动复制', 'warning');
    }
  };

  const clearStock = async (onlyUsed: boolean) => {
    const ok = await dialog.confirm(
      '确认清空',
      onlyUsed
        ? `确定清空规则「${rule.name}」中所有已使用的卡密吗？`
        : `确定清空规则「${rule.name}」的全部卡密吗？此操作不可恢复。`,
    );
    if (ok) clearMutation.mutate(onlyUsed);
  };

  const stats = stockQuery.data?.stats || { total: 0, used: 0, available: 0 };
  const items = stockQuery.data?.items || [];

  return (
    <Stack spacing={2}>
      {error && (
        <Alert severity="error" onClose={() => setError(null)}>
          {error}
        </Alert>
      )}

      <Stack direction="row" spacing={1} alignItems="center" flexWrap="wrap" rowGap={1}>
        <Chip label={`总计 ${stats.total}`} size="small" variant="outlined" />
        <Chip label={`可用 ${stats.available}`} size="small" color="success" />
        <Chip label={`已用 ${stats.used}`} size="small" color="default" />
        <Box sx={{ flex: 1 }} />
        <Button
          size="small"
          variant="outlined"
          color="warning"
          disabled={stats.used === 0 || clearMutation.isPending}
          onClick={() => void clearStock(true)}
        >
          清空已用
        </Button>
        <Button
          size="small"
          variant="outlined"
          color="error"
          disabled={stats.total === 0 || clearMutation.isPending}
          onClick={() => void clearStock(false)}
        >
          清空全部
        </Button>
      </Stack>

      <TextField
        label="新增卡密（每行一条）"
        multiline
        minRows={4}
        fullWidth
        placeholder={'CARD-XXXX-0001\nCARD-XXXX-0002\nCARD-XXXX-0003'}
        value={text}
        onChange={(e) => setText(e.target.value)}
        helperText={`待添加 ${pendingCount} 条 · 新增内容将追加到现有库存`}
      />
      <Stack direction="row" spacing={1} alignItems="center" flexWrap="wrap" rowGap={1}>
        <Button
          variant="contained"
          startIcon={<AddIcon />}
          disabled={!text.trim() || addMutation.isPending}
          onClick={() => addMutation.mutate(text)}
        >
          {addMutation.isPending ? '添加中...' : '添加到库存'}
        </Button>
        <Button
          variant="outlined"
          startIcon={<UploadFileIcon />}
          onClick={() => fileInputRef.current?.click()}
        >
          导入 TXT / CSV
        </Button>
        <input
          ref={fileInputRef}
          type="file"
          accept=".txt,.csv,text/plain,text/csv"
          hidden
          onChange={onFileChange}
        />
      </Stack>

      <Divider />

      <Stack
        direction={{ xs: 'column', sm: 'row' }}
        spacing={1}
        justifyContent="space-between"
        alignItems={{ xs: 'stretch', sm: 'center' }}
      >
        <ToggleButtonGroup
          size="small"
          exclusive
          value={filter}
          onChange={(_, v) => {
            if (v !== null) setFilter(v);
          }}
          sx={{ alignSelf: 'flex-start' }}
        >
          <ToggleButton value="">全部</ToggleButton>
          <ToggleButton value="available">可用</ToggleButton>
          <ToggleButton value="used">已使用</ToggleButton>
        </ToggleButtonGroup>
        <Typography variant="caption" color="text.secondary">
          当前显示 {items.length} 条
        </Typography>
      </Stack>

      <Box
        sx={{
          border: 1,
          borderColor: 'divider',
          borderRadius: 2,
          maxHeight: 320,
          overflowY: 'auto',
          p: 1,
        }}
      >
        {stockQuery.isLoading ? (
          <Typography variant="body2" color="text.secondary" sx={{ p: 1 }}>
            加载中...
          </Typography>
        ) : items.length === 0 ? (
          <Typography variant="body2" color="text.secondary" sx={{ p: 2, textAlign: 'center' }}>
            {filter === 'used'
              ? '暂无已使用的卡密'
              : filter === 'available'
                ? '暂无可用卡密，请在上方添加'
                : '暂无库存卡密'}
          </Typography>
        ) : (
          items.map((item) => (
            <Box
              key={item.id}
              sx={{
                display: 'flex',
                alignItems: 'center',
                gap: 1,
                py: 0.75,
                px: 1,
                borderBottom: 1,
                borderColor: 'divider',
                '&:last-child': { borderBottom: 0 },
              }}
            >
              <Box sx={{ minWidth: 0, flex: 1 }}>
                <Typography
                  variant="body2"
                  sx={{
                    fontFamily: 'ui-monospace, SFMono-Regular, Menlo, Consolas, monospace',
                    wordBreak: 'break-all',
                    fontWeight: item.status === 'available' ? 600 : 400,
                    color: item.status === 'used' ? 'text.secondary' : 'text.primary',
                  }}
                >
                  {item.content}
                </Typography>
                <Stack direction="row" spacing={1} alignItems="center" sx={{ mt: 0.25 }}>
                  <Chip
                    size="small"
                    label={
                      item.status === 'used'
                        ? '已使用'
                        : item.status === 'disabled'
                          ? '停用'
                          : '可用'
                    }
                    color={item.status === 'used' ? 'default' : 'success'}
                    sx={{ height: 20, fontSize: 11 }}
                  />
                  {item.status === 'used' && item.usedOrderId && (
                    <Typography variant="caption" color="text.secondary">
                      订单：{item.usedOrderId}
                    </Typography>
                  )}
                  {item.status === 'used' && item.usedAt && (
                    <Typography variant="caption" color="text.secondary">
                      {formatTime(item.usedAt)}
                    </Typography>
                  )}
                </Stack>
              </Box>
              <Tooltip title="复制卡密">
                <IconButton size="small" onClick={() => copyContent(item.content)}>
                  <ContentCopyIcon fontSize="small" />
                </IconButton>
              </Tooltip>
              <Tooltip title="删除">
                <IconButton
                  size="small"
                  color="error"
                  onClick={() => deleteMutation.mutate(item.id)}
                >
                  <DeleteOutlineIcon fontSize="small" />
                </IconButton>
              </Tooltip>
            </Box>
          ))
        )}
      </Box>
    </Stack>
  );
}
