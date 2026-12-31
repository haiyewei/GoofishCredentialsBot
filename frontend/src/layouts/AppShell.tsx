import AccountTreeIcon from '@mui/icons-material/AccountTree';
import ArticleIcon from '@mui/icons-material/Article';
import Brightness4Icon from '@mui/icons-material/Brightness4';
import Brightness7Icon from '@mui/icons-material/Brightness7';
import ConfirmationNumberIcon from '@mui/icons-material/ConfirmationNumber';
import ForumIcon from '@mui/icons-material/Forum';
import Inventory2Icon from '@mui/icons-material/Inventory2';
import LogoutIcon from '@mui/icons-material/Logout';
import MenuIcon from '@mui/icons-material/Menu';
import PeopleIcon from '@mui/icons-material/People';
import SettingsIcon from '@mui/icons-material/Settings';
import ShoppingCartIcon from '@mui/icons-material/ShoppingCart';
import SmartToyIcon from '@mui/icons-material/SmartToy';
import DashboardIcon from '@mui/icons-material/SpaceDashboard';
import StorefrontIcon from '@mui/icons-material/Storefront';
import UploadIcon from '@mui/icons-material/Upload';
import {
  AppBar,
  Avatar,
  Box,
  Chip,
  Divider,
  Drawer,
  IconButton,
  List,
  ListItem,
  ListItemButton,
  ListItemIcon,
  ListItemText,
  type PaletteMode,
  Toolbar,
  Tooltip,
  Typography,
  useMediaQuery,
  useTheme,
} from '@mui/material';
import { type ReactNode, useState } from 'react';
import { Outlet, Link as RouterLink, useLocation } from 'react-router-dom';
import { useAuth } from '../hooks/useAuth';
import { useWebSocketPush } from '../hooks/useWebSocketPush';

const DRAWER_WIDTH = 240;

const NAV_GROUPS = [
  {
    title: '业务运营',
    items: [
      { to: '/dashboard', label: '仪表盘', icon: DashboardIcon },
      { to: '/accounts', label: '账号管理', icon: PeopleIcon },
      { to: '/goods', label: '商品管理', icon: Inventory2Icon },
      { to: '/orders', label: '订单管理', icon: ShoppingCartIcon },
      { to: '/conversations', label: '对话消息', icon: ForumIcon },
    ],
  },
  {
    title: '自动化',
    items: [
      { to: '/autosell', label: '自动发货', icon: UploadIcon },
      { to: '/cards', label: '卡密库存', icon: ConfirmationNumberIcon },
      { to: '/workflow', label: '发货流程', icon: AccountTreeIcon },
      { to: '/autoreply', label: '自动回复', icon: SmartToyIcon },
    ],
  },
  {
    title: '系统',
    items: [
      { to: '/logs', label: '日志审计', icon: ArticleIcon },
      { to: '/settings', label: '系统设置', icon: SettingsIcon },
    ],
  },
];

const ALL_NAV = NAV_GROUPS.flatMap((g) => g.items);

export default function AppShell({
  mode,
  onToggleMode,
}: {
  mode: PaletteMode;
  onToggleMode: () => void;
}) {
  const theme = useTheme();
  const isDesktop = useMediaQuery(theme.breakpoints.up('md'));
  const location = useLocation();
  const [mobileOpen, setMobileOpen] = useState(false);
  const { user, logout } = useAuth();
  const wsConnected = useWebSocketPush();

  const current = ALL_NAV.find(
    (n) => location.pathname === n.to || location.pathname.startsWith(`${n.to}/`),
  );

  const renderNav = (items: typeof ALL_NAV) =>
    items.map((item) => {
      const Icon = item.icon;
      const active = location.pathname === item.to || location.pathname.startsWith(`${item.to}/`);
      return (
        <ListItem key={item.to} disablePadding>
          <ListItemButton
            component={RouterLink}
            to={item.to}
            selected={active}
            onClick={() => setMobileOpen(false)}
            sx={{
              borderRadius: 2,
              mx: 1.25,
              mb: 0.25,
              py: 0.75,
              position: 'relative',
              '&.Mui-selected': {
                bgcolor: 'primary.main',
                color: 'primary.contrastText',
                '& .MuiListItemIcon-root': { color: 'primary.contrastText' },
                '&:hover': { bgcolor: 'primary.main' },
              },
            }}
          >
            <ListItemIcon sx={{ minWidth: 32 }}>
              <Icon sx={{ fontSize: 20 }} />
            </ListItemIcon>
            <ListItemText
              primary={item.label}
              slotProps={{ primary: { sx: { fontSize: 14, fontWeight: active ? 600 : 500 } } }}
            />
          </ListItemButton>
        </ListItem>
      );
    });

  const drawer = (
    <Box sx={{ display: 'flex', flexDirection: 'column', height: '100%' }}>
      <Box sx={{ px: 2.5, py: 2, display: 'flex', alignItems: 'center', gap: 1.25 }}>
        <Box
          sx={{
            width: 34,
            height: 34,
            borderRadius: 2,
            bgcolor: 'primary.main',
            color: 'primary.contrastText',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
          }}
        >
          <StorefrontIcon fontSize="small" />
        </Box>
        <Box>
          <Typography sx={{ fontWeight: 800, lineHeight: 1.15, fontSize: 16 }}>
            GoofishCBot
          </Typography>
          <Typography variant="caption" color="text.secondary">
            闲鱼卡密机器人后台
          </Typography>
        </Box>
      </Box>
      <Divider />
      <List sx={{ py: 1.5, flex: 1, overflowY: 'auto' }}>
        {NAV_GROUPS.map((group) => (
          <Box key={group.title} sx={{ mb: 1.25 }}>
            <Typography
              variant="caption"
              sx={{
                px: 2.5,
                py: 0.5,
                display: 'block',
                color: 'text.secondary',
                fontWeight: 600,
                letterSpacing: 0.6,
              }}
            >
              {group.title}
            </Typography>
            {renderNav(group.items)}
          </Box>
        ))}
      </List>
      <Divider />
      <Box sx={{ p: 1.5, display: 'flex', alignItems: 'center', gap: 1.25 }}>
        <Avatar sx={{ width: 32, height: 32, fontSize: 13, bgcolor: 'secondary.main' }}>
          {(user?.username || 'A').slice(0, 1).toUpperCase()}
        </Avatar>
        <Box sx={{ flex: 1, minWidth: 0 }}>
          <Typography variant="body2" sx={{ fontWeight: 600 }} noWrap>
            {user?.username || 'admin'}
          </Typography>
          <Typography variant="caption" color="text.secondary">
            {user?.role === 'admin' ? '管理员' : user?.role || '用户'}
          </Typography>
        </Box>
        <Tooltip title="退出登录">
          <IconButton size="small" onClick={() => void logout()}>
            <LogoutIcon fontSize="small" />
          </IconButton>
        </Tooltip>
      </Box>
    </Box>
  );

  return (
    <Box sx={{ display: 'flex', height: '100vh', overflow: 'hidden' }}>
      {isDesktop ? (
        <Drawer
          variant="permanent"
          sx={{
            width: DRAWER_WIDTH,
            flexShrink: 0,
            '& .MuiDrawer-paper': {
              width: DRAWER_WIDTH,
              boxSizing: 'border-box',
              borderRightColor: 'divider',
            },
          }}
        >
          {drawer}
        </Drawer>
      ) : (
        <Drawer
          variant="temporary"
          open={mobileOpen}
          onClose={() => setMobileOpen(false)}
          sx={{ '& .MuiDrawer-paper': { width: DRAWER_WIDTH } }}
        >
          {drawer}
        </Drawer>
      )}

      <Box sx={{ flex: 1, minWidth: 0, display: 'flex', flexDirection: 'column' }}>
        <AppBar
          position="static"
          color="default"
          elevation={0}
          sx={{ borderBottom: 1, borderColor: 'divider', backdropFilter: 'blur(8px)' }}
        >
          <Toolbar sx={{ gap: 1 }}>
            {!isDesktop && (
              <IconButton edge="start" onClick={() => setMobileOpen(true)} sx={{ mr: 0.5 }}>
                <MenuIcon />
              </IconButton>
            )}
            <Box sx={{ flex: 1, minWidth: 0 }}>
              <Typography variant="caption" color="text.secondary" display="block" lineHeight={1}>
                管理后台 / {current?.label || '概览'}
              </Typography>
              <Typography variant="subtitle1" noWrap>
                {current?.label || 'GoofishCBot'}
              </Typography>
            </Box>
            <Chip
              size="small"
              variant="outlined"
              color={wsConnected ? 'success' : 'default'}
              label={wsConnected ? '实时推送已连接' : '实时推送重连中'}
              sx={{ display: { xs: 'none', sm: 'inline-flex' } }}
            />
            <Tooltip title={mode === 'dark' ? '切换到浅色主题' : '切换到深色主题'}>
              <IconButton onClick={onToggleMode} aria-label="切换主题">
                {mode === 'dark' ? <Brightness7Icon /> : <Brightness4Icon />}
              </IconButton>
            </Tooltip>
          </Toolbar>
        </AppBar>

        <Box
          component="main"
          sx={{
            flex: 1,
            minHeight: 0,
            overflowY: 'auto',
            overflowX: 'hidden',
            p: { xs: 2, md: 3.5 },
          }}
        >
          <Box
            sx={{
              maxWidth: 1560,
              mx: 'auto',
              width: '100%',
              height: '100%',
              minHeight: 0,
              display: 'flex',
              flexDirection: 'column',
            }}
          >
            <Outlet />
          </Box>
        </Box>
      </Box>
    </Box>
  );
}

export function AuthLayout({ children }: { children: ReactNode }) {
  return (
    <Box
      sx={{
        minHeight: '100vh',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        p: 2,
        bgcolor: 'background.default',
        backgroundImage:
          'radial-gradient(circle at 20% 20%, rgba(79,70,229,0.12), transparent 35%), radial-gradient(circle at 80% 80%, rgba(8,145,178,0.1), transparent 35%)',
      }}
    >
      <Box sx={{ width: '100%', maxWidth: 420 }}>{children}</Box>
    </Box>
  );
}
