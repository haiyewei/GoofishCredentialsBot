import QrCode2Icon from '@mui/icons-material/QrCode2';
import RefreshIcon from '@mui/icons-material/Refresh';
import {
  Alert,
  Box,
  Button,
  Chip,
  CircularProgress,
  Stack,
  TextField,
  Typography,
} from '@mui/material';
import * as QRCode from 'qrcode';
import { useEffect, useRef, useState } from 'react';
import { accountsApi } from '../api';
import type { AccountView } from '../types/api';
import { useToast } from './ToastProvider';

type QrStatus = 'idle' | 'starting' | 'waiting' | 'scanned' | 'expired' | 'error' | 'confirmed';

interface Props {
  name: string;
  onNameChange: (value: string) => void;
  onSuccess: (account: AccountView) => void;
}

export default function QrLoginPanel({ name, onNameChange, onSuccess }: Props) {
  const toast = useToast();
  const [status, setStatus] = useState<QrStatus>('idle');
  const [sessionId, setSessionId] = useState<string | null>(null);
  const [qrDataUrl, setQrDataUrl] = useState<string | null>(null);
  const [message, setMessage] = useState('');
  const [error, setError] = useState<string | null>(null);
  const nameRef = useRef(name);
  const onSuccessRef = useRef(onSuccess);

  useEffect(() => {
    nameRef.current = name;
  }, [name]);

  useEffect(() => {
    onSuccessRef.current = onSuccess;
  }, [onSuccess]);

  useEffect(() => {
    if (!sessionId) return;
    let stopped = false;
    let busy = false;

    const poll = async () => {
      if (busy || stopped) return;
      busy = true;
      try {
        const res = await accountsApi.qrPoll(sessionId, nameRef.current || undefined);
        if (stopped) return;
        if (res.status === 'waiting') {
          setStatus('waiting');
          setMessage('请使用闲鱼 App 扫描二维码');
        } else if (res.status === 'scanned') {
          setStatus('scanned');
          setMessage(res.message || '已扫码，请在手机闲鱼上确认登录');
        } else if (res.status === 'expired') {
          setStatus('expired');
          setMessage(res.message || '二维码已过期，请重新生成');
          setSessionId(null);
        } else if (res.status === 'error') {
          setStatus('error');
          setError(res.message || '二维码登录失败');
          setSessionId(null);
        } else if (res.status === 'confirmed') {
          setStatus('confirmed');
          setMessage('登录成功');
          setSessionId(null);
          toast('扫码登录成功');
          if (res.account) onSuccessRef.current(res.account);
        }
      } catch (e) {
        if (stopped) return;
        setStatus('error');
        setError(e instanceof Error ? e.message : '查询登录状态失败');
        setSessionId(null);
      } finally {
        busy = false;
      }
    };

    void poll();
    const timer = window.setInterval(() => void poll(), 2000);
    return () => {
      stopped = true;
      window.clearInterval(timer);
    };
  }, [sessionId, toast]);

  const start = async () => {
    setStatus('starting');
    setError(null);
    setMessage('');
    setSessionId(null);
    setQrDataUrl(null);
    try {
      const res = await accountsApi.qrStart(name.trim() || undefined);
      const dataUrl = await QRCode.toDataURL(res.codeContent, {
        width: 220,
        margin: 1,
        errorCorrectionLevel: 'M',
      });
      setQrDataUrl(dataUrl);
      setStatus('waiting');
      setMessage('请使用闲鱼 App 扫描二维码');
      setSessionId(res.sessionId);
    } catch (e) {
      setStatus('error');
      setError(e instanceof Error ? e.message : '生成二维码失败');
    }
  };

  const active = status === 'waiting' || status === 'scanned' || status === 'starting';

  return (
    <Stack spacing={2} alignItems="center" sx={{ py: 1 }}>
      <TextField
        label="账号名称（可选）"
        size="small"
        fullWidth
        value={name}
        onChange={(e) => onNameChange(e.target.value)}
        placeholder="留空默认使用闲鱼昵称 / 用户 ID 后四位"
        helperText="用于在账号列表中标识此账号"
        disabled={status === 'confirmed'}
      />

      <Box
        sx={{
          width: 236,
          height: 236,
          borderRadius: 2.5,
          border: 1,
          borderColor: status === 'scanned' ? 'warning.main' : 'divider',
          bgcolor: 'background.default',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          position: 'relative',
          overflow: 'hidden',
        }}
      >
        {qrDataUrl ? (
          <Box
            component="img"
            src={qrDataUrl}
            alt="闲鱼登录二维码"
            sx={{ width: 224, height: 224, display: 'block' }}
          />
        ) : status === 'starting' ? (
          <CircularProgress />
        ) : (
          <Stack alignItems="center" spacing={1}>
            <QrCode2Icon sx={{ fontSize: 56, opacity: 0.25 }} />
            <Typography variant="caption" color="text.secondary">
              点击下方按钮生成登录二维码
            </Typography>
          </Stack>
        )}
        {status === 'scanned' && qrDataUrl && (
          <Box
            sx={{
              position: 'absolute',
              inset: 0,
              bgcolor: 'rgba(0,0,0,0.45)',
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              p: 2,
              textAlign: 'center',
            }}
          >
            <Typography variant="body2" sx={{ color: '#fff', fontWeight: 600 }}>
              已扫码，请在手机闲鱼上确认登录
            </Typography>
          </Box>
        )}
      </Box>

      <Stack
        direction="row"
        spacing={1}
        alignItems="center"
        flexWrap="wrap"
        justifyContent="center"
      >
        {status === 'waiting' && (
          <>
            <CircularProgress size={14} />
            <Chip size="small" color="info" label="等待扫码" />
          </>
        )}
        {status === 'scanned' && <Chip size="small" color="warning" label="待手机确认" />}
        {status === 'expired' && <Chip size="small" color="error" label="二维码已过期" />}
        {status === 'error' && <Chip size="small" color="error" label="生成失败" />}
        {status === 'confirmed' && <Chip size="small" color="success" label="登录成功" />}
        {status === 'idle' && <Chip size="small" variant="outlined" label="未生成" />}
      </Stack>

      {message && status !== 'error' && (
        <Typography variant="body2" color="text.secondary" textAlign="center">
          {message}
        </Typography>
      )}
      {error && (
        <Alert severity="error" sx={{ width: '100%' }} onClose={() => setError(null)}>
          {error}
        </Alert>
      )}

      {active && sessionId ? (
        <Button
          size="small"
          variant="outlined"
          startIcon={<RefreshIcon />}
          onClick={() => void start()}
          disabled={status === 'starting'}
        >
          刷新二维码
        </Button>
      ) : (
        <Button
          variant="contained"
          startIcon={<QrCode2Icon />}
          onClick={() => void start()}
          disabled={status === 'starting' || status === 'confirmed'}
        >
          {status === 'expired' || status === 'error' ? '重新生成二维码' : '生成登录二维码'}
        </Button>
      )}

      <Typography variant="caption" color="text.secondary" textAlign="center">
        打开闲鱼 App → 首页左上角「扫一扫」，扫描二维码并在手机上确认登录。
        <br />
        登录成功后会自动保存 Cookie 并添加账号。
      </Typography>
    </Stack>
  );
}
