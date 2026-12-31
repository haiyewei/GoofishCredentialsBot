import type { PaletteMode } from '@mui/material';
import { Box, CircularProgress, CssBaseline, ThemeProvider } from '@mui/material';
import { BrowserRouter, Navigate, Route, Routes } from 'react-router-dom';
import { DialogProvider } from './components/DialogProvider';
import { ToastProvider } from './components/ToastProvider';
import { AuthProvider, useAuth } from './hooks/useAuth';
import { useThemeMode } from './hooks/useThemeMode';
import AppShell from './layouts/AppShell';
import AccountsPage from './pages/accounts/AccountsPage';
import LoginPage from './pages/auth/LoginPage';
import SetupPage from './pages/auth/SetupPage';
import AutoReplyPage from './pages/autoreply/AutoReplyPage';
import AutoSellPage from './pages/autosell/AutoSellPage';
import CardsPage from './pages/cards/CardsPage';
import ConversationsPage from './pages/conversations/ConversationsPage';
import DashboardPage from './pages/dashboard/DashboardPage';
import { ForbiddenPage, NotFoundPage } from './pages/errors/ErrorPages';
import GoodsPage from './pages/goods/GoodsPage';
import LogsPage from './pages/logs/LogsPage';
import OrdersPage from './pages/orders/OrdersPage';
import SettingsPage from './pages/settings/SettingsPage';
import WorkflowPage from './pages/workflow/WorkflowPage';

function AuthGate({ mode, onToggleMode }: { mode: PaletteMode; onToggleMode: () => void }) {
  const { loading, needsSetup, user } = useAuth();

  if (loading) {
    return (
      <Box
        sx={{ minHeight: '100vh', display: 'flex', alignItems: 'center', justifyContent: 'center' }}
      >
        <CircularProgress />
      </Box>
    );
  }
  if (needsSetup) return <SetupPage />;
  if (!user) return <LoginPage />;

  return (
    <Routes>
      <Route element={<AppShell mode={mode} onToggleMode={onToggleMode} />}>
        <Route index element={<Navigate to="/dashboard" replace />} />
        <Route path="/dashboard" element={<DashboardPage />} />
        <Route path="/accounts" element={<AccountsPage />} />
        <Route path="/goods" element={<GoodsPage />} />
        <Route path="/orders" element={<OrdersPage />} />
        <Route path="/conversations" element={<ConversationsPage />} />
        <Route path="/autoreply" element={<AutoReplyPage />} />
        <Route path="/autosell" element={<AutoSellPage />} />
        <Route path="/cards" element={<CardsPage />} />
        <Route path="/workflow" element={<WorkflowPage />} />
        <Route path="/logs" element={<LogsPage />} />
        <Route path="/settings" element={<SettingsPage />} />
        <Route path="/403" element={<ForbiddenPage />} />
        <Route path="/404" element={<NotFoundPage />} />
        <Route path="*" element={<Navigate to="/404" replace />} />
      </Route>
    </Routes>
  );
}

export default function App() {
  const { mode, theme, toggle } = useThemeMode();
  return (
    <ThemeProvider theme={theme}>
      <CssBaseline />
      <DialogProvider>
        <ToastProvider>
          <AuthProvider>
            <BrowserRouter>
              <AuthGate mode={mode} onToggleMode={toggle} />
            </BrowserRouter>
          </AuthProvider>
        </ToastProvider>
      </DialogProvider>
    </ThemeProvider>
  );
}
