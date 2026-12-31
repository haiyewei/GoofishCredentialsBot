import {
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogContentText,
  DialogTitle,
} from '@mui/material';
import { createContext, type ReactNode, useContext, useState } from 'react';

interface DialogState {
  title: string;
  message: string;
  resolve?: (ok: boolean) => void;
  showCancel: boolean;
}

interface DialogContextValue {
  confirm: (title: string, message: string) => Promise<boolean>;
  alert: (title: string, message: string) => Promise<void>;
}

const DialogContext = createContext<DialogContextValue | null>(null);

export function DialogProvider({ children }: { children: ReactNode }) {
  const [state, setDialogState] = useState<DialogState | null>(null);

  const confirm = (title: string, message: string) =>
    new Promise<boolean>((resolve) => {
      setDialogState({ title, message, resolve, showCancel: true });
    });

  const alert = (title: string, message: string) =>
    new Promise<void>((resolve) => {
      setDialogState({
        title,
        message,
        resolve: () => resolve(),
        showCancel: false,
      });
    });

  const close = (ok: boolean) => {
    state?.resolve?.(ok);
    setDialogState(null);
  };

  return (
    <DialogContext.Provider value={{ confirm, alert }}>
      {children}
      <Dialog open={Boolean(state)} onClose={() => close(false)} maxWidth="xs" fullWidth>
        <DialogTitle>{state?.title}</DialogTitle>
        <DialogContent>
          <DialogContentText sx={{ whiteSpace: 'pre-wrap' }}>{state?.message}</DialogContentText>
        </DialogContent>
        <DialogActions>
          {state?.showCancel && <Button onClick={() => close(false)}>取消</Button>}
          <Button variant="contained" onClick={() => close(true)}>
            确定
          </Button>
        </DialogActions>
      </Dialog>
    </DialogContext.Provider>
  );
}

export function useDialog() {
  const ctx = useContext(DialogContext);
  if (!ctx) throw new Error('useDialog must be used inside DialogProvider');
  return ctx;
}
