import AccountTreeIcon from '@mui/icons-material/AccountTree';
import CheckCircleIcon from '@mui/icons-material/CheckCircle';
import ChevronRightIcon from '@mui/icons-material/ChevronRight';
import ConfirmationNumberIcon from '@mui/icons-material/ConfirmationNumber';
import ForumIcon from '@mui/icons-material/Forum';
import Inventory2Icon from '@mui/icons-material/Inventory2';
import PeopleIcon from '@mui/icons-material/People';
import RefreshIcon from '@mui/icons-material/Refresh';
import ShoppingCartIcon from '@mui/icons-material/ShoppingCart';
import SmartToyIcon from '@mui/icons-material/SmartToy';
import UploadIcon from '@mui/icons-material/Upload';
import {
  Alert,
  Avatar,
  Box,
  Button,
  Card,
  CardContent,
  Chip,
  CircularProgress,
  Stack,
  Typography,
} from '@mui/material';
import { useQuery } from '@tanstack/react-query';
import { Link as RouterLink } from 'react-router-dom';
import { accountsApi, systemApi } from '../../api';
import PageHeader from '../../components/PageHeader';
import StatsCard, { EmptyBox, formatRelative, formatTime } from '../../components/StatsCard';

const QUICK_ACTIONS = [
  { to: '/accounts', label: '账号管理', icon: PeopleIcon },
  { to: '/orders', label: '订单管理', icon: ShoppingCartIcon },
  { to: '/autosell', label: '自动发货', icon: UploadIcon },
  { to: '/cards', label: '卡密库存', icon: ConfirmationNumberIcon },
  { to: '/autoreply', label: '自动回复', icon: SmartToyIcon },
  { to: '/workflow', label: '发货流程', icon: AccountTreeIcon },
  { to: '/conversations', label: '对话消息', icon: ForumIcon },
  { to: '/goods', label: '商品管理', icon: Inventory2Icon },
];

export default function DashboardPage() {
  const statsQuery = useQuery({
    queryKey: ['dashboard'],
    queryFn: () => systemApi.dashboard(),
    refetchInterval: 15000,
  });
  const accountsQuery = useQuery({
    queryKey: ['accounts'],
    queryFn: () => accountsApi.list().then((r) => r.accounts),
  });

  if (statsQuery.isLoading) {
    return (
      <Box sx={{ display: 'flex', justifyContent: 'center', py: 10 }}>
        <CircularProgress />
      </Box>
    );
  }
  if (statsQuery.isError) {
    return <Alert severity="error">加载失败：{(statsQuery.error as Error).message}</Alert>;
  }
  const s = (statsQuery.data || {}) as Record<string, number | string | undefined>;
  const accounts = accountsQuery.data || [];
  const connectedCount = accounts.filter((a) => a.status.connected).length;

  const cards = [
    {
      label: '在线账号',
      value: `${s.accountsConnected ?? 0} / ${s.accountsTotal ?? 0}`,
      icon: <PeopleIcon />,
      accent: '#4f46e5',
    },
    {
      label: '会话数',
      value: s.conversations ?? 0,
      icon: <ForumIcon />,
      accent: '#0891b2',
    },
    {
      label: '消息数',
      value: s.messages ?? 0,
      icon: <ForumIcon />,
      accent: '#0ea5e9',
    },
    {
      label: '订单数',
      value: s.orders ?? 0,
      hint: `待发货 ${s.pendingShipment ?? 0}`,
      icon: <ShoppingCartIcon />,
      accent: '#f59e0b',
    },
    {
      label: '工作流',
      value: s.workflows ?? 0,
      hint: `执行中 ${s.activeExecutions ?? 0}`,
      icon: <AccountTreeIcon />,
      accent: '#ec4899',
    },
    {
      label: '成功发货',
      value: s.deliveriesSuccess ?? 0,
      icon: <CheckCircleIcon />,
      accent: '#16a34a',
    },
  ];

  return (
    <Box>
      <PageHeader
        title="仪表盘"
        actions={
          <Button
            variant="outlined"
            size="small"
            startIcon={<RefreshIcon />}
            onClick={() => {
              statsQuery.refetch();
              accountsQuery.refetch();
            }}
          >
            刷新
          </Button>
        }
      />

      <Box
        sx={{
          display: 'grid',
          gridTemplateColumns: { xs: 'repeat(2, minmax(0, 1fr))', lg: 'repeat(3, minmax(0, 1fr))' },
          gap: 2.5,
          mb: 3.5,
        }}
      >
        {cards.map((c) => (
          <StatsCard
            key={c.label}
            label={c.label}
            value={c.value}
            hint={c.hint}
            icon={c.icon}
            accent={c.accent}
          />
        ))}
      </Box>

      <Box
        sx={{
          display: 'grid',
          gap: 2.5,
          gridTemplateColumns: { xs: '1fr', lg: 'minmax(0, 1.3fr) minmax(0, 1fr)' },
          alignItems: 'start',
        }}
      >
        <Card>
          <CardContent>
            <Stack
              direction="row"
              alignItems="center"
              justifyContent="space-between"
              sx={{ mb: 1.5 }}
            >
              <Box>
                <Typography variant="subtitle1">账号状态</Typography>
                <Typography variant="caption" color="text.secondary">
                  已连接 {connectedCount} / 共 {accounts.length} 个账号
                </Typography>
              </Box>
              <Button
                size="small"
                endIcon={<ChevronRightIcon />}
                component={RouterLink}
                to="/accounts"
              >
                管理账号
              </Button>
            </Stack>

            {accountsQuery.isLoading ? (
              <Typography variant="body2" color="text.secondary">
                加载中...
              </Typography>
            ) : accounts.length === 0 ? (
              <EmptyBox
                text="暂无账号，先到账号管理添加闲鱼 Cookie"
                icon={<PeopleIcon />}
                action={
                  <Button variant="contained" size="small" component={RouterLink} to="/accounts">
                    去添加账号
                  </Button>
                }
              />
            ) : (
              <Stack spacing={1}>
                {accounts.map((a) => (
                  <Box
                    key={a.id}
                    sx={{
                      display: 'flex',
                      alignItems: 'center',
                      gap: 1.5,
                      p: 1.25,
                      border: 1,
                      borderColor: 'divider',
                      borderRadius: 2,
                      flexWrap: 'wrap',
                    }}
                  >
                    <Avatar
                      src={a.avatarUrl || undefined}
                      sx={{
                        width: 36,
                        height: 36,
                        bgcolor: a.status.connected ? 'success.main' : 'action.selected',
                        fontSize: 14,
                      }}
                    >
                      {(a.nickname || a.name || '?').slice(0, 1)}
                    </Avatar>
                    <Box sx={{ flex: 1, minWidth: 140 }}>
                      <Stack direction="row" spacing={0.75} alignItems="center" flexWrap="wrap">
                        <Typography variant="body2" sx={{ fontWeight: 600 }}>
                          {a.name}
                        </Typography>
                        <Chip
                          size="small"
                          color={a.status.connected ? 'success' : 'default'}
                          label={a.status.connected ? '已连接' : '未连接'}
                        />
                        {!a.enabled && <Chip size="small" label="已禁用" />}
                        {!a.hasCookies && <Chip size="small" color="warning" label="缺少 Cookie" />}
                      </Stack>
                      <Typography variant="caption" color="text.secondary" display="block">
                        平台用户：{a.platformUserId || '-'} · 平台昵称：{a.nickname || '-'}
                      </Typography>
                      <Typography variant="caption" color="text.secondary">
                        心跳：{formatRelative(a.status.lastHeartbeatAt)}（
                        {formatTime(a.status.lastHeartbeatAt)}）
                      </Typography>
                      {a.status.lastError && (
                        <Typography variant="caption" color="error" display="block">
                          错误：{a.status.lastError}
                        </Typography>
                      )}
                    </Box>
                    {a.remark && (
                      <Typography variant="caption" color="text.secondary">
                        {a.remark}
                      </Typography>
                    )}
                  </Box>
                ))}
              </Stack>
            )}
          </CardContent>
        </Card>

        <Card>
          <CardContent>
            <Typography variant="subtitle1" sx={{ mb: 0.5 }}>
              快捷入口
            </Typography>
            <Box
              sx={{
                display: 'grid',
                gridTemplateColumns: 'repeat(2, minmax(0, 1fr))',
                gap: 1,
                mt: 1.5,
              }}
            >
              {QUICK_ACTIONS.map((item) => {
                const Icon = item.icon;
                return (
                  <Button
                    key={item.to}
                    component={RouterLink}
                    to={item.to}
                    variant="outlined"
                    color="inherit"
                    sx={{
                      justifyContent: 'flex-start',
                      textAlign: 'left',
                      py: 1.25,
                      px: 1.5,
                      borderColor: 'divider',
                      '&:hover': { borderColor: 'primary.main', bgcolor: 'action.hover' },
                    }}
                  >
                    <Box
                      sx={{
                        width: 32,
                        height: 32,
                        borderRadius: 1.5,
                        bgcolor: 'action.hover',
                        display: 'flex',
                        alignItems: 'center',
                        justifyContent: 'center',
                        mr: 1.25,
                        color: 'primary.dark',
                        flexShrink: 0,
                      }}
                    >
                      <Icon sx={{ fontSize: 18 }} />
                    </Box>
                    <Typography variant="body2" sx={{ fontWeight: 600 }} noWrap>
                      {item.label}
                    </Typography>
                  </Button>
                );
              })}
            </Box>
          </CardContent>
        </Card>
      </Box>
    </Box>
  );
}
