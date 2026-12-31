import RefreshIcon from '@mui/icons-material/Refresh';
import SearchIcon from '@mui/icons-material/Search';
import ShoppingCartIcon from '@mui/icons-material/ShoppingCart';
import {
  Alert,
  Box,
  Button,
  Card,
  CardContent,
  Chip,
  CircularProgress,
  Divider,
  Drawer,
  IconButton,
  InputAdornment,
  Stack,
  Table,
  TableBody,
  TableCell,
  TableContainer,
  TableHead,
  TableRow,
  TextField,
  ToggleButton,
  ToggleButtonGroup,
  Typography,
  useMediaQuery,
  useTheme,
} from '@mui/material';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { ordersApi } from '../../api';
import { useDialog } from '../../components/DialogProvider';
import PageHeader from '../../components/PageHeader';
import { EmptyBox, formatTime } from '../../components/StatsCard';
import { useToast } from '../../components/ToastProvider';
import type { Order } from '../../types/api';

const STATUS_COLORS: Record<string, 'default' | 'warning' | 'info' | 'success' | 'error'> = {
  pending_payment: 'warning',
  paid: 'info',
  pending_shipment: 'warning',
  pending_receipt: 'info',
  completed: 'success',
  closed: 'default',
};

const STATUS_OPTIONS = [
  { value: '', label: '全部' },
  { value: 'pending_payment', label: '待付款' },
  { value: 'pending_shipment', label: '待发货' },
  { value: 'pending_receipt', label: '待收货' },
  { value: 'completed', label: '交易成功' },
  { value: 'closed', label: '已关闭' },
];

export default function OrdersPage() {
  const theme = useTheme();
  const isMobile = useMediaQuery(theme.breakpoints.down('md'));
  const queryClient = useQueryClient();
  const dialog = useDialog();
  const toast = useToast();
  const [status, setStatus] = useState('');
  const [keyword, setKeyword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [selectedOrderId, setSelectedOrderId] = useState<string | null>(null);

  const {
    data,
    isLoading,
    error: queryError,
    refetch,
    isFetching,
  } = useQuery({
    queryKey: ['orders', status],
    queryFn: () => ordersApi.list({ status: status || undefined, limit: 100 }),
  });

  const detailQuery = useQuery({
    queryKey: ['order', selectedOrderId],
    queryFn: () => ordersApi.get(selectedOrderId as string).then((r) => r.order),
    enabled: Boolean(selectedOrderId),
  });

  const invalidate = () => queryClient.invalidateQueries({ queryKey: ['orders'] });

  const shipMutation = useMutation({
    mutationFn: ({ id, mode }: { id: string; mode: 'virtual' | 'freeshipping' }) =>
      ordersApi.ship(id, mode),
    onSuccess: (_res, vars) => {
      setError(null);
      toast(`订单 ${vars.id} 已${vars.mode === 'freeshipping' ? '免拼' : '虚拟'}发货`);
      invalidate();
      if (selectedOrderId === vars.id) detailQuery.refetch();
    },
    onError: (e) => {
      setError(e instanceof Error ? e.message : '发货失败');
      toast(e instanceof Error ? e.message : '发货失败', 'error');
    },
  });

  const refreshMutation = useMutation({
    mutationFn: (id: string) => ordersApi.refresh(id),
    onSuccess: (_res, id) => {
      toast(`订单 ${id} 已同步`);
      invalidate();
      if (selectedOrderId === id) detailQuery.refetch();
    },
    onError: (e) => {
      setError(e instanceof Error ? e.message : '刷新失败');
      toast(e instanceof Error ? e.message : '刷新失败', 'error');
    },
  });

  const ship = async (orderId: string, mode: 'virtual' | 'freeshipping') => {
    const ok = await dialog.confirm(
      '确认发货',
      `确定以「${mode === 'freeshipping' ? '免拼发货' : '虚拟发货'}」方式发货订单 ${orderId}？`,
    );
    if (ok) shipMutation.mutate({ id: orderId, mode });
  };

  const orders = (data?.orders || []).filter((o) => {
    if (!keyword.trim()) return true;
    const kw = keyword.trim().toLowerCase();
    return (
      o.orderId.toLowerCase().includes(kw) ||
      (o.itemTitle || '').toLowerCase().includes(kw) ||
      (o.buyerNickname || '').toLowerCase().includes(kw)
    );
  });

  const renderActions = (o: Order, inDrawer = false) => (
    <Stack direction={inDrawer ? 'column' : 'row'} spacing={1}>
      <Button
        size="small"
        variant="outlined"
        color="inherit"
        startIcon={<RefreshIcon />}
        onClick={(e) => {
          e.stopPropagation();
          refreshMutation.mutate(o.orderId);
        }}
        disabled={refreshMutation.isPending}
      >
        同步
      </Button>
      <Button
        size="small"
        variant="contained"
        onClick={(e) => {
          e.stopPropagation();
          void ship(o.orderId, 'virtual');
        }}
        disabled={shipMutation.isPending}
      >
        虚拟发货
      </Button>
      <Button
        size="small"
        variant="outlined"
        onClick={(e) => {
          e.stopPropagation();
          void ship(o.orderId, 'freeshipping');
        }}
        disabled={shipMutation.isPending}
      >
        免拼发货
      </Button>
    </Stack>
  );

  const selected = detailQuery.data;

  return (
    <Box>
      <PageHeader
        title="订单管理"
        actions={
          <Button
            variant="outlined"
            size="small"
            startIcon={<RefreshIcon />}
            onClick={() => void refetch()}
            disabled={isFetching}
          >
            刷新列表
          </Button>
        }
      />
      {error && (
        <Alert severity="error" sx={{ mb: 2 }} onClose={() => setError(null)}>
          {error}
        </Alert>
      )}
      {queryError && <Alert severity="error">{(queryError as Error).message}</Alert>}

      <Stack
        direction={{ xs: 'column', md: 'row' }}
        spacing={1.5}
        alignItems={{ xs: 'stretch', md: 'center' }}
        sx={{ mb: 2.5 }}
      >
        <ToggleButtonGroup
          exclusive
          size="small"
          value={status}
          onChange={(_, v) => {
            if (v !== null) setStatus(v);
          }}
          sx={{
            flexWrap: 'nowrap',
            maxWidth: '100%',
            overflowX: 'auto',
            alignSelf: 'stretch',
            '& .MuiToggleButton-root': {
              px: { xs: 0.9, sm: 1.5 },
              py: 0.5,
              fontSize: { xs: 12, sm: 13 },
              whiteSpace: 'nowrap',
            },
          }}
        >
          {STATUS_OPTIONS.map((opt) => (
            <ToggleButton key={opt.value} value={opt.value} sx={{ px: 1.5, py: 0.5 }}>
              {opt.label}
            </ToggleButton>
          ))}
        </ToggleButtonGroup>
        <Box sx={{ flex: 1 }} />
        <TextField
          label="搜索订单号 / 商品 / 买家"
          size="small"
          value={keyword}
          onChange={(e) => setKeyword(e.target.value)}
          sx={{ width: { xs: '100%', md: 260 } }}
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
        <Chip
          label={`共 ${data?.total ?? 0} 条`}
          size="small"
          variant="outlined"
          sx={{ alignSelf: { xs: 'flex-start', md: 'center' } }}
        />
      </Stack>

      {isLoading ? (
        <Box sx={{ display: 'flex', justifyContent: 'center', py: 8 }}>
          <CircularProgress />
        </Box>
      ) : orders.length === 0 ? (
        <Card>
          <EmptyBox text={keyword ? '没有匹配的订单' : '暂无订单'} icon={<ShoppingCartIcon />} />
        </Card>
      ) : isMobile ? (
        <Stack spacing={2}>
          {orders.map((o) => (
            <Card
              key={o.orderId}
              sx={{ cursor: 'pointer' }}
              onClick={() => setSelectedOrderId(o.orderId)}
            >
              <CardContent sx={{ p: 1.5, display: 'flex', flexDirection: 'column', gap: 1 }}>
                <Stack
                  direction="row"
                  justifyContent="space-between"
                  alignItems="flex-start"
                  gap={1}
                >
                  <Stack
                    direction="row"
                    spacing={1}
                    alignItems="center"
                    sx={{ minWidth: 0, flex: 1 }}
                  >
                    {o.itemImageUrl && (
                      <Box
                        component="img"
                        src={o.itemImageUrl}
                        alt=""
                        sx={{
                          width: 42,
                          height: 42,
                          borderRadius: 1,
                          objectFit: 'cover',
                          flexShrink: 0,
                        }}
                      />
                    )}
                    <Box sx={{ minWidth: 0 }}>
                      <Typography
                        variant="body2"
                        sx={{ fontWeight: 600 }}
                        noWrap
                        title={o.itemTitle || ''}
                      >
                        {o.itemTitle || '-'}
                      </Typography>
                      <Typography
                        variant="caption"
                        color="text.secondary"
                        noWrap
                        display="block"
                        sx={{ fontFamily: 'monospace', fontSize: 11 }}
                      >
                        {o.orderId}
                      </Typography>
                    </Box>
                  </Stack>
                  <Chip
                    size="small"
                    color={STATUS_COLORS[o.statusKey] || 'default'}
                    label={o.statusText || o.statusKey}
                  />
                </Stack>
                <Stack
                  direction="row"
                  justifyContent="space-between"
                  alignItems="center"
                  flexWrap="wrap"
                  gap={0.5}
                >
                  <Typography variant="body2" color="text.secondary">
                    买家：{o.buyerNickname || o.buyerId || '-'} ·{' '}
                    <Box component="span" sx={{ fontWeight: 700, color: 'text.primary' }}>
                      {o.priceCents != null ? `¥${(o.priceCents / 100).toFixed(2)}` : '-'}
                    </Box>
                  </Typography>
                  <Typography variant="caption" color="text.secondary">
                    {formatTime(o.createdAt)}
                  </Typography>
                </Stack>
                {renderActions(o)}
              </CardContent>
            </Card>
          ))}
        </Stack>
      ) : (
        <TableContainer
          component={Box}
          sx={{ border: 1, borderColor: 'divider', borderRadius: 2.5, overflowX: 'auto' }}
        >
          <Table size="small">
            <TableHead>
              <TableRow>
                <TableCell>订单号</TableCell>
                <TableCell>商品</TableCell>
                <TableCell>买家</TableCell>
                <TableCell align="right">金额</TableCell>
                <TableCell>状态</TableCell>
                <TableCell>创建时间</TableCell>
                <TableCell align="right">操作</TableCell>
              </TableRow>
            </TableHead>
            <TableBody>
              {orders.map((o) => (
                <TableRow
                  key={o.orderId}
                  hover
                  onClick={() => setSelectedOrderId(o.orderId)}
                  sx={{ cursor: 'pointer' }}
                >
                  <TableCell sx={{ fontFamily: 'monospace', fontSize: 12 }}>{o.orderId}</TableCell>
                  <TableCell>
                    <Stack direction="row" spacing={1} alignItems="center">
                      {o.itemImageUrl && (
                        <Box
                          component="img"
                          src={o.itemImageUrl}
                          alt=""
                          sx={{ width: 32, height: 32, borderRadius: 1, objectFit: 'cover' }}
                        />
                      )}
                      <Typography variant="body2" noWrap title={o.itemTitle || ''}>
                        {o.itemTitle || '-'}
                      </Typography>
                    </Stack>
                  </TableCell>
                  <TableCell>{o.buyerNickname || o.buyerId || '-'}</TableCell>
                  <TableCell align="right">
                    {o.priceCents != null ? `¥${(o.priceCents / 100).toFixed(2)}` : '-'}
                  </TableCell>
                  <TableCell>
                    <Chip
                      size="small"
                      color={STATUS_COLORS[o.statusKey] || 'default'}
                      label={o.statusText || o.statusKey}
                    />
                  </TableCell>
                  <TableCell sx={{ color: 'text.secondary', fontSize: 12 }}>
                    {formatTime(o.createdAt)}
                  </TableCell>
                  <TableCell align="right">{renderActions(o)}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </TableContainer>
      )}

      <Drawer
        anchor="right"
        open={Boolean(selectedOrderId)}
        onClose={() => setSelectedOrderId(null)}
        slotProps={{ paper: { sx: { width: { xs: '100%', sm: 420 } } } }}
      >
        <Box sx={{ p: 2.5, display: 'flex', flexDirection: 'column', gap: 1.5, height: '100%' }}>
          <Stack direction="row" alignItems="center" justifyContent="space-between">
            <Typography variant="subtitle1" sx={{ fontWeight: 700 }}>
              订单详情
            </Typography>
            <IconButton size="small" onClick={() => setSelectedOrderId(null)} aria-label="关闭">
              ✕
            </IconButton>
          </Stack>
          <Divider />
          {detailQuery.isLoading ? (
            <Box sx={{ display: 'flex', justifyContent: 'center', py: 6 }}>
              <CircularProgress size={28} />
            </Box>
          ) : !selected ? (
            <Alert severity="error">
              {detailQuery.error instanceof Error ? detailQuery.error.message : '无法加载订单'}
            </Alert>
          ) : (
            <>
              <Stack direction="row" spacing={1} alignItems="center" flexWrap="wrap">
                <Chip
                  size="small"
                  color={STATUS_COLORS[selected.statusKey] || 'default'}
                  label={selected.statusText || selected.statusKey}
                />
                <Typography
                  variant="caption"
                  color="text.secondary"
                  sx={{ fontFamily: 'monospace' }}
                >
                  {selected.orderId}
                </Typography>
              </Stack>
              <Stack direction="row" spacing={1.5} alignItems="center">
                {selected.itemImageUrl && (
                  <Box
                    component="img"
                    src={selected.itemImageUrl}
                    alt=""
                    sx={{ width: 56, height: 56, borderRadius: 1.5, objectFit: 'cover' }}
                  />
                )}
                <Box>
                  <Typography variant="body2" sx={{ fontWeight: 600 }}>
                    {selected.itemTitle || '未知商品'}
                  </Typography>
                  <Typography variant="h6" sx={{ fontWeight: 700 }}>
                    {selected.priceCents != null
                      ? `¥${(selected.priceCents / 100).toFixed(2)}`
                      : '-'}
                  </Typography>
                </Box>
              </Stack>
              <Box
                sx={{
                  display: 'grid',
                  gridTemplateColumns: '1fr 1fr',
                  gap: 1,
                  p: 1.5,
                  borderRadius: 2,
                  bgcolor: 'action.hover',
                }}
              >
                {[
                  ['账号 ID', selected.accountId],
                  ['买家', selected.buyerNickname || selected.buyerId || '-'],
                  ['商品 ID', selected.itemId || '-'],
                  ['数量', String(selected.quantity)],
                  ['下单时间', formatTime(selected.orderAt)],
                  ['付款时间', formatTime(selected.payAt)],
                  ['发货时间', formatTime(selected.shipAt)],
                  ['完成时间', formatTime(selected.completeAt)],
                ].map(([k, v]) => (
                  <Box key={k}>
                    <Typography variant="caption" color="text.secondary">
                      {k}
                    </Typography>
                    <Typography variant="body2" sx={{ wordBreak: 'break-all' }}>
                      {v}
                    </Typography>
                  </Box>
                ))}
              </Box>
              <Divider />
              <Typography variant="body2" color="text.secondary">
                操作
              </Typography>
              {renderActions(selected, true)}
            </>
          )}
        </Box>
      </Drawer>
    </Box>
  );
}
