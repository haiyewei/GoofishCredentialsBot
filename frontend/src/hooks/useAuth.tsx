import { createContext, type ReactNode, useCallback, useContext, useEffect, useState } from 'react';
import { authApi } from '../api';
import type { UserInfo } from '../types/api';

interface AuthState {
  loading: boolean;
  needsSetup: boolean;
  user: UserInfo | null;
  login: (username: string, password: string) => Promise<void>;
  setup: (username: string, password: string, displayName?: string) => Promise<void>;
  logout: () => Promise<void>;
  refresh: () => Promise<void>;
}

const AuthContext = createContext<AuthState | null>(null);

export function AuthProvider({ children }: { children: ReactNode }) {
  const [loading, setLoading] = useState(true);
  const [needsSetup, setNeedsSetup] = useState(false);
  const [user, setUser] = useState<UserInfo | null>(null);

  const refresh = useCallback(async () => {
    try {
      const res = await authApi.status();
      setNeedsSetup(res.needsSetup);
      setUser(res.authenticated ? (res.user ?? null) : null);
    } catch {
      setNeedsSetup(false);
      setUser(null);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const login = async (username: string, password: string) => {
    const res = await authApi.login({ username, password });
    setUser(res.user);
    setNeedsSetup(false);
  };

  const setup = async (username: string, password: string, displayName?: string) => {
    const res = await authApi.setup({ username, password, displayName });
    setUser(res.user);
    setNeedsSetup(false);
  };

  const logout = async () => {
    await authApi.logout().catch(() => undefined);
    setUser(null);
  };

  return (
    <AuthContext.Provider value={{ loading, needsSetup, user, login, setup, logout, refresh }}>
      {children}
    </AuthContext.Provider>
  );
}

export function useAuth() {
  const ctx = useContext(AuthContext);
  if (!ctx) throw new Error('useAuth must be used inside AuthProvider');
  return ctx;
}
