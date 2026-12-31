import ArticleIcon from '@mui/icons-material/Article';
import DeleteSweepIcon from '@mui/icons-material/DeleteSweep';
import SaveIcon from '@mui/icons-material/Save';
import SecurityIcon from '@mui/icons-material/Security';
import SmartToyIcon from '@mui/icons-material/SmartToy';
import VisibilityIcon from '@mui/icons-material/Visibility';
import VisibilityOffIcon from '@mui/icons-material/VisibilityOff';
import {
  Alert,
  Box,
  Button,
  Card,
  CardContent,
  Checkbox,
  Chip,
  CircularProgress,
  Divider,
  FormControl,
  FormControlLabel,
  IconButton,
  InputAdornment,
  InputLabel,
  MenuItem,
  Select,
  Stack,
  TextField,
  Typography,
} from '@mui/material';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useEffect, useState } from 'react';
import { systemApi } from '../../api';
import PageHeader from '../../components/PageHeader';
import { useToast } from '../../components/ToastProvider';

export default function SettingsPage() {
  const qc = useQueryClient();
  const toast = useToast();
  const [form, setForm] = useState({
    aiEnabled: false,
    aiBaseUrl: '',
    aiModel: '',
    aiSystemPrompt: '',
    logLevel: 'info',
    sessionTtlHours: 168,
    appTimezone: 'Asia/Shanghai',
  });
  const [apiKey, setApiKey] = useState('');
  const [showKey, setShowKey] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const settingsQuery = useQuery({
    queryKey: ['settings'],
    queryFn: () => systemApi.settings().then((r) => r.settings),
  });

  useEffect(() => {
    if (settingsQuery.data) {
      const s = settingsQuery.data;
      setForm({
        aiEnabled: s.aiEnabled,
        aiBaseUrl: s.aiBaseUrl,
        aiModel: s.aiModel,
        aiSystemPrompt: s.aiSystemPrompt,
        logLevel: s.logLevel,
        sessionTtlHours: s.sessionTtlHours,
        appTimezone: s.appTimezone,
      });
    }
  }, [settingsQuery.data]);

  const save = useMutation({
    mutationFn: () =>
      systemApi.updateSettings({
        ...form,
        ...(apiKey.trim() ? { aiApiKey: apiKey.trim() } : {}),
      }),
    onSuccess: () => {
      setApiKey('');
      setError(null);
      toast('设置已保存');
      qc.invalidateQueries({ queryKey: ['settings'] });
    },
    onError: (e) => {
      setError(e instanceof Error ? e.message : '保存失败');
      toast(e instanceof Error ? e.message : '保存失败', 'error');
    },
  });

  const clearKey = useMutation({
    mutationFn: () => systemApi.updateSettings({ clearAiApiKey: true }),
    onSuccess: () => {
      toast('已清除 API Key');
      qc.invalidateQueries({ queryKey: ['settings'] });
    },
    onError: (e) => toast(e instanceof Error ? e.message : '操作失败', 'error'),
  });

  const testAi = useMutation({
    mutationFn: () => systemApi.testAi(),
    onSuccess: () => {
      setError(null);
      toast('AI 连接测试成功');
    },
    onError: (e) => {
      setError(e instanceof Error ? e.message : '测试失败');
      toast(e instanceof Error ? e.message : '测试失败', 'error');
    },
  });

  if (settingsQuery.isLoading) {
    return (
      <Box sx={{ display: 'flex', justifyContent: 'center', py: 10 }}>
        <CircularProgress />
      </Box>
    );
  }

  const keyConfigured = settingsQuery.data?.aiApiKeyConfigured ?? false;

  return (
    <Box>
      <PageHeader
        title="系统设置"
        actions={
          <Button
            variant="contained"
            startIcon={<SaveIcon />}
            onClick={() => save.mutate()}
            disabled={save.isPending}
          >
            {save.isPending ? '保存中...' : '保存设置'}
          </Button>
        }
      />
      {error && (
        <Alert severity="error" sx={{ mb: 2 }} onClose={() => setError(null)}>
          {error}
        </Alert>
      )}

      <Box
        sx={{
          display: 'grid',
          gap: 2.5,
          gridTemplateColumns: { xs: '1fr', lg: 'minmax(0, 1.5fr) minmax(0, 1fr)' },
          alignItems: 'start',
        }}
      >
        <Card>
          <CardContent>
            <Stack
              direction="row"
              spacing={1.25}
              alignItems="center"
              flexWrap="wrap"
              sx={{ mb: 2 }}
            >
              <Box
                sx={{
                  width: 36,
                  height: 36,
                  borderRadius: 2,
                  bgcolor: 'action.hover',
                  color: 'primary.dark',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                }}
              >
                <SmartToyIcon fontSize="small" />
              </Box>
              <Box sx={{ flex: 1 }}>
                <Typography variant="subtitle1">AI 回复服务</Typography>
              </Box>
              <Chip
                size="small"
                color={keyConfigured ? 'success' : 'warning'}
                label={keyConfigured ? 'Key 已配置' : '未配置 Key'}
                variant={keyConfigured ? 'filled' : 'outlined'}
              />
            </Stack>
            <Divider sx={{ mb: 2 }} />
            <Stack spacing={2} sx={{ maxWidth: 680 }}>
              <FormControlLabel
                control={
                  <Checkbox
                    checked={form.aiEnabled}
                    onChange={(e) => setForm({ ...form, aiEnabled: e.target.checked })}
                  />
                }
                label="启用 AI 回复"
              />
              <TextField
                label="API Base URL"
                size="small"
                fullWidth
                placeholder="https://api.openai.com/v1"
                value={form.aiBaseUrl}
                onChange={(e) => setForm({ ...form, aiBaseUrl: e.target.value })}
                helperText="兼容 OpenAI 的 /chat/completions 接口地址"
              />
              <TextField
                label="模型"
                size="small"
                value={form.aiModel}
                onChange={(e) => setForm({ ...form, aiModel: e.target.value })}
              />
              <TextField
                label="新的 API Key（留空则不修改）"
                size="small"
                type={showKey ? 'text' : 'password'}
                value={apiKey}
                onChange={(e) => setApiKey(e.target.value)}
                helperText={
                  keyConfigured ? '已保存密钥，出于安全不回显；输入新值将覆盖' : '尚未配置 API Key'
                }
                slotProps={{
                  input: {
                    endAdornment: (
                      <InputAdornment position="end">
                        <IconButton
                          size="small"
                          onClick={() => setShowKey((v) => !v)}
                          aria-label="显示或隐藏 API Key"
                        >
                          {showKey ? (
                            <VisibilityOffIcon fontSize="small" />
                          ) : (
                            <VisibilityIcon fontSize="small" />
                          )}
                        </IconButton>
                      </InputAdornment>
                    ),
                  },
                }}
              />
              <TextField
                label="全局系统提示词"
                size="small"
                multiline
                minRows={4}
                placeholder="你是一个闲鱼卖家的智能客服助手，请用简洁友好的语气回复买家的消息。"
                value={form.aiSystemPrompt}
                onChange={(e) => setForm({ ...form, aiSystemPrompt: e.target.value })}
              />
              <Stack direction="row" spacing={1} flexWrap="wrap">
                <Button
                  variant="outlined"
                  onClick={() => testAi.mutate()}
                  disabled={testAi.isPending}
                >
                  测试 AI 连接
                </Button>
                <Button
                  variant="outlined"
                  color="warning"
                  startIcon={<DeleteSweepIcon />}
                  onClick={() => clearKey.mutate()}
                  disabled={clearKey.isPending || !keyConfigured}
                >
                  清除 API Key
                </Button>
              </Stack>
            </Stack>
          </CardContent>
        </Card>

        <Stack spacing={2.5}>
          <Card>
            <CardContent>
              <Stack
                direction="row"
                spacing={1.25}
                alignItems="center"
                flexWrap="wrap"
                sx={{ mb: 2 }}
              >
                <Box
                  sx={{
                    width: 36,
                    height: 36,
                    borderRadius: 2,
                    bgcolor: 'action.hover',
                    color: 'secondary.main',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                  }}
                >
                  <SecurityIcon fontSize="small" />
                </Box>
                <Typography variant="subtitle1">会话与安全</Typography>
              </Stack>
              <Divider sx={{ mb: 2 }} />
              <Stack spacing={2}>
                <TextField
                  label="会话有效期（小时）"
                  size="small"
                  type="number"
                  value={form.sessionTtlHours}
                  onChange={(e) =>
                    setForm({ ...form, sessionTtlHours: Math.max(1, Number(e.target.value) || 1) })
                  }
                  helperText="修改后对新登录会话生效"
                />
                <TextField
                  label="时区"
                  size="small"
                  value={form.appTimezone}
                  onChange={(e) => setForm({ ...form, appTimezone: e.target.value })}
                />
              </Stack>
            </CardContent>
          </Card>

          <Card>
            <CardContent>
              <Stack
                direction="row"
                spacing={1.25}
                alignItems="center"
                flexWrap="wrap"
                sx={{ mb: 2 }}
              >
                <Box
                  sx={{
                    width: 36,
                    height: 36,
                    borderRadius: 2,
                    bgcolor: 'action.hover',
                    color: 'warning.main',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                  }}
                >
                  <ArticleIcon fontSize="small" />
                </Box>
                <Typography variant="subtitle1">日志</Typography>
              </Stack>
              <Divider sx={{ mb: 2 }} />
              <FormControl size="small" fullWidth>
                <InputLabel>日志级别</InputLabel>
                <Select
                  label="日志级别"
                  value={form.logLevel}
                  onChange={(e) => setForm({ ...form, logLevel: e.target.value })}
                >
                  <MenuItem value="debug">debug</MenuItem>
                  <MenuItem value="info">info</MenuItem>
                  <MenuItem value="warn">warn</MenuItem>
                  <MenuItem value="error">error</MenuItem>
                </Select>
              </FormControl>
            </CardContent>
          </Card>
        </Stack>
      </Box>
    </Box>
  );
}
