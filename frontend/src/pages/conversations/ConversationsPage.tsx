import AddCommentIcon from '@mui/icons-material/AddComment';
import ArrowBackIcon from '@mui/icons-material/ArrowBack';
import CheckCircleIcon from '@mui/icons-material/CheckCircle';
import ForumIcon from '@mui/icons-material/Forum';
import HistoryIcon from '@mui/icons-material/History';
import ImageIcon from '@mui/icons-material/Image';
import KeyboardArrowDownIcon from '@mui/icons-material/KeyboardArrowDown';
import RefreshIcon from '@mui/icons-material/Refresh';
import SearchIcon from '@mui/icons-material/Search';
import SendIcon from '@mui/icons-material/Send';
import SyncIcon from '@mui/icons-material/Sync';
import {
  Alert,
  Avatar,
  Badge,
  Box,
  Button,
  Card,
  Chip,
  CircularProgress,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  Divider,
  Fab,
  FormControl,
  IconButton,
  InputAdornment,
  InputLabel,
  List,
  ListItemButton,
  ListItemText,
  MenuItem,
  Select,
  Skeleton,
  Stack,
  TextField,
  Tooltip,
  Typography,
  useMediaQuery,
  useTheme,
} from '@mui/material';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { accountsApi, conversationsApi } from '../../api';
import PageHeader from '../../components/PageHeader';
import { EmptyBox, formatRelative } from '../../components/StatsCard';
import { useToast } from '../../components/ToastProvider';
import type { Conversation, Message } from '../../types/api';

function dayKey(ms: number): string {
  const d = new Date(ms);
  return `${d.getFullYear()}-${d.getMonth()}-${d.getDate()}`;
}

function dayLabel(ms: number): string {
  const d = new Date(ms);
  const now = new Date();
  if (dayKey(ms) === dayKey(now.getTime())) return '今天';
  const yesterday = new Date(now);
  yesterday.setDate(now.getDate() - 1);
  if (dayKey(ms) === dayKey(yesterday.getTime())) return '昨天';
  return `${d.getMonth() + 1}月${d.getDate()}日`;
}

function messageTime(m: Message): number {
  return m.platformTimeAt ?? m.createdAt;
}

function formatClock(ms: number): string {
  const d = new Date(ms);
  return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
}

export default function ConversationsPage() {
  const theme = useTheme();
  const isMobile = useMediaQuery(theme.breakpoints.down('md'));
  const queryClient = useQueryClient();
  const toast = useToast();
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [text, setText] = useState('');
  const [search, setSearch] = useState('');
  const [accountFilter, setAccountFilter] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [newOpen, setNewOpen] = useState(false);
  const [newChat, setNewChat] = useState({
    accountId: '',
    buyerId: '',
    itemId: '',
    text: '',
  });
  const [showScroll, setShowScroll] = useState(false);
  const scrollRef = useRef<HTMLDivElement>(null);
  const imageInputRef = useRef<HTMLInputElement>(null);
  const syncedRef = useRef<Set<number>>(new Set());

  const conversationsQuery = useQuery({
    queryKey: ['conversations'],
    queryFn: () => conversationsApi.list({ limit: 100 }),
    refetchInterval: 10000,
  });
  const accountsQuery = useQuery({
    queryKey: ['accounts'],
    queryFn: () => accountsApi.list().then((r) => r.accounts),
  });

  const messagesQuery = useQuery({
    queryKey: ['messages', selectedId],
    queryFn: () => conversationsApi.messages(selectedId as number, 200),
    enabled: selectedId !== null,
    refetchInterval: 5000,
  });

  useEffect(() => {
    if (selectedId === null) return;
    let cancelled = false;
    const id = selectedId;
    void conversationsApi
      .markRead(id)
      .then(() => {
        if (cancelled) return;
        queryClient.setQueryData<{ conversations: Conversation[]; total: number }>(
          ['conversations'],
          (old) =>
            old
              ? {
                  ...old,
                  conversations: old.conversations.map((c) =>
                    c.id === id ? { ...c, unreadCount: 0 } : c,
                  ),
                }
              : old,
        );
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [selectedId, queryClient]);

  const messages = useMemo(() => {
    const list = messagesQuery.data?.messages || [];
    return [...list].sort((a, b) => {
      const diff = messageTime(a) - messageTime(b);
      return diff !== 0 ? diff : a.id - b.id;
    });
  }, [messagesQuery.data]);
  const messageCount = messages.length;

  useEffect(() => {
    if (selectedId !== null && messageCount >= 0 && scrollRef.current) {
      scrollRef.current.scrollTop = scrollRef.current.scrollHeight;
      setShowScroll(false);
    }
  }, [messageCount, selectedId]);

  const replaceConversation = useCallback(
    (updated: Conversation) => {
      queryClient.setQueryData<{ conversations: Conversation[]; total: number }>(
        ['conversations'],
        (old) =>
          old
            ? {
                ...old,
                conversations: old.conversations.map((c) => (c.id === updated.id ? updated : c)),
              }
            : old,
      );
    },
    [queryClient],
  );

  const syncProfileMutation = useMutation({
    mutationFn: (id: number) => conversationsApi.syncProfile(id),
    onSuccess: (res) => {
      replaceConversation(res.conversation);
      toast('买家资料已同步');
    },
    onError: (e) => toast(e instanceof Error ? e.message : '同步买家资料失败', 'error'),
  });

  const syncHistoryMutation = useMutation({
    mutationFn: (id: number) => conversationsApi.syncHistory(id),
    onSuccess: (res, id) => {
      if (res.conversation) replaceConversation(res.conversation);
      queryClient.invalidateQueries({ queryKey: ['messages', id] });
      queryClient.invalidateQueries({ queryKey: ['conversations'] });
      toast(res.synced > 0 ? `已同步 ${res.synced} 条历史消息` : '历史消息已是最新');
    },
    onError: (e) => toast(e instanceof Error ? e.message : '同步历史消息失败', 'error'),
  });

  const sendImageMutation = useMutation({
    mutationFn: (payload: { id: number; dataUrl: string; filename: string }) =>
      conversationsApi.sendImage(payload.id, payload.dataUrl, payload.filename),
    onSuccess: () => {
      setError(null);
      queryClient.invalidateQueries({ queryKey: ['messages', selectedId] });
      queryClient.invalidateQueries({ queryKey: ['conversations'] });
    },
    onError: (e) => {
      const msg = e instanceof Error ? e.message : '图片发送失败';
      setError(msg);
      toast(msg, 'error');
    },
  });

  const sendMutation = useMutation({
    mutationFn: (payload: { id: number; text: string }) =>
      conversationsApi.send(payload.id, payload.text),
    onSuccess: () => {
      setText('');
      setError(null);
      queryClient.invalidateQueries({ queryKey: ['messages', selectedId] });
      queryClient.invalidateQueries({ queryKey: ['conversations'] });
    },
    onError: (e) => {
      const msg = e instanceof Error ? e.message : '发送失败';
      setError(msg);
      toast(msg, 'error');
    },
  });

  const createConversationMutation = useMutation({
    mutationFn: (payload: { accountId: string; buyerId: string; itemId?: string; text?: string }) =>
      conversationsApi.create(payload),
    onSuccess: (res) => {
      setNewOpen(false);
      setNewChat({ accountId: '', buyerId: '', itemId: '', text: '' });
      queryClient.invalidateQueries({ queryKey: ['conversations'] });
      setSelectedId(res.conversation.id);
      toast(res.message ? '会话已创建并发送消息' : '会话已创建');
    },
    onError: (e) => {
      const msg = e instanceof Error ? e.message : '发起私信失败';
      setError(msg);
      toast(msg, 'error');
    },
  });

  const conversations = conversationsQuery.data?.conversations || [];

  // 自动补全缺少头像/昵称的买家资料（每会话只尝试一次）
  useEffect(() => {
    const pending = conversations.filter(
      (c) => !c.buyerAvatarUrl && c.buyerId && !syncedRef.current.has(c.id),
    );
    if (pending.length === 0) return;
    let cancelled = false;
    void (async () => {
      for (const c of pending.slice(0, 8)) {
        syncedRef.current.add(c.id);
        try {
          const res = await conversationsApi.syncProfile(c.id);
          if (!cancelled && res.conversation) replaceConversation(res.conversation);
        } catch {
          // 忽略失败，可在聊天头部手动点击同步资料
        }
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [conversations, replaceConversation]);

  const filtered = useMemo(() => {
    const kw = search.trim().toLowerCase();
    return conversations.filter((c) => {
      if (accountFilter && c.accountId !== accountFilter) return false;
      if (!kw) return true;
      return (
        (c.buyerName || '').toLowerCase().includes(kw) ||
        (c.buyerId || '').toLowerCase().includes(kw) ||
        (c.lastMessage || '').toLowerCase().includes(kw)
      );
    });
  }, [conversations, search, accountFilter]);

  const selected = conversations.find((c) => c.id === selectedId);
  const accountName = (id?: string) =>
    accountsQuery.data?.find((a) => a.id === id)?.name || id || '-';

  const send = () => {
    if (selectedId !== null && text.trim() && !sendMutation.isPending) {
      sendMutation.mutate({ id: selectedId, text: text.trim() });
    }
  };

  const pickImage = () => {
    if (selectedId === null || sendImageMutation.isPending) return;
    imageInputRef.current?.click();
  };

  const handleImagePick = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = '';
    if (!file || selectedId === null) return;
    if (!file.type.startsWith('image/')) {
      toast('只能发送图片文件', 'error');
      return;
    }
    if (file.size > 10 * 1024 * 1024) {
      toast('图片不能超过 10MB', 'error');
      return;
    }
    const reader = new FileReader();
    reader.onload = () => {
      const dataUrl = typeof reader.result === 'string' ? reader.result : '';
      if (!dataUrl) {
        toast('读取图片失败', 'error');
        return;
      }
      sendImageMutation.mutate({ id: selectedId, dataUrl, filename: file.name });
    };
    reader.onerror = () => toast('读取图片失败', 'error');
    reader.readAsDataURL(file);
  };

  const handleScroll = (e: React.UIEvent<HTMLDivElement>) => {
    const el = e.currentTarget;
    const nearBottom = el.scrollHeight - el.scrollTop - el.clientHeight < 80;
    setShowScroll(!nearBottom);
  };

  // 按天分组，同时计算连续消息是否隐藏头像
  const grouped = useMemo(() => {
    const groups: { key: string; label: string; items: Message[] }[] = [];
    for (const m of messages) {
      const key = dayKey(messageTime(m));
      const last = groups[groups.length - 1];
      if (!last || last.key !== key) {
        groups.push({ key, label: dayLabel(messageTime(m)), items: [m] });
      } else {
        last.items.push(m);
      }
    }
    return groups;
  }, [messages]);

  const showList = !isMobile || selectedId === null;
  const showChat = !isMobile || selectedId !== null;

  return (
    <Box sx={{ height: '100%', display: 'flex', flexDirection: 'column', minHeight: 0 }}>
      <PageHeader
        title="对话消息"
        actions={
          <>
            <Button
              variant="contained"
              size="small"
              startIcon={<AddCommentIcon />}
              onClick={() => {
                const defaultAccount = accountFilter || accountsQuery.data?.[0]?.id || '';
                setNewChat({ accountId: defaultAccount, buyerId: '', itemId: '', text: '' });
                setNewOpen(true);
              }}
              disabled={!accountsQuery.data?.length}
            >
              发起私信
            </Button>
            <Button
              variant="outlined"
              size="small"
              startIcon={<RefreshIcon />}
              onClick={() => {
                void conversationsQuery.refetch();
                if (selectedId !== null) void messagesQuery.refetch();
              }}
            >
              刷新
            </Button>
          </>
        }
      />
      {error && (
        <Alert severity="error" sx={{ mb: 1.5 }} onClose={() => setError(null)}>
          {error}
        </Alert>
      )}

      <Card
        sx={{
          flex: 1,
          minHeight: 0,
          display: 'flex',
          overflow: 'hidden',
          position: 'relative',
        }}
      >
        {showList && (
          <Box
            sx={{
              width: { xs: '100%', md: 320 },
              borderRight: { md: 1 },
              borderColor: 'divider',
              display: 'flex',
              flexDirection: 'column',
              flexShrink: 0,
              bgcolor: 'background.paper',
            }}
          >
            <Box sx={{ p: 1.5, display: 'flex', flexDirection: 'column', gap: 1 }}>
              <TextField
                size="small"
                fullWidth
                placeholder="搜索买家 / 消息内容"
                value={search}
                onChange={(e) => setSearch(e.target.value)}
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
              <FormControl size="small" fullWidth>
                <InputLabel>账号筛选</InputLabel>
                <Select
                  label="账号筛选"
                  value={accountFilter}
                  onChange={(e) => setAccountFilter(e.target.value)}
                >
                  <MenuItem value="">全部账号</MenuItem>
                  {accountsQuery.data?.map((a) => (
                    <MenuItem key={a.id} value={a.id}>
                      {a.name}
                    </MenuItem>
                  ))}
                </Select>
              </FormControl>
            </Box>
            <Divider />
            <Box sx={{ px: 2, py: 1, display: 'flex', justifyContent: 'space-between' }}>
              <Typography variant="caption" color="text.secondary">
                会话列表
              </Typography>
              <Typography variant="caption" color="text.secondary">
                {filtered.length} 个会话
              </Typography>
            </Box>

            <Box sx={{ flex: 1, overflowY: 'auto' }}>
              {conversationsQuery.isLoading ? (
                <Box sx={{ p: 1.5 }}>
                  {[0, 1, 2, 3].map((i) => (
                    <Stack key={i} direction="row" spacing={1.5} sx={{ p: 1 }}>
                      <Skeleton variant="circular" width={40} height={40} />
                      <Box sx={{ flex: 1 }}>
                        <Skeleton width="60%" height={20} />
                        <Skeleton width="90%" height={16} />
                      </Box>
                    </Stack>
                  ))}
                </Box>
              ) : filtered.length === 0 ? (
                <EmptyBox
                  text={
                    search || accountFilter
                      ? '没有匹配的会话'
                      : '暂无会话，收到买家消息后会显示在这里'
                  }
                  icon={<ForumIcon />}
                />
              ) : (
                <List disablePadding>
                  {filtered.map((c) => {
                    const active = c.id === selectedId;
                    return (
                      <ListItemButton
                        key={c.id}
                        selected={active}
                        onClick={() => setSelectedId(c.id)}
                        sx={{
                          py: 1.25,
                          px: 1.5,
                          alignItems: 'flex-start',
                          borderLeft: '3px solid',
                          borderLeftColor: active ? 'primary.main' : 'transparent',
                          '&.Mui-selected': { bgcolor: 'action.selected' },
                          '&.Mui-selected:hover': { bgcolor: 'action.selected' },
                        }}
                      >
                        <Badge
                          badgeContent={c.unreadCount}
                          color="error"
                          max={99}
                          sx={{ mr: 1.5, mt: 0.5 }}
                        >
                          <Avatar
                            src={c.buyerAvatarUrl || undefined}
                            sx={{ width: 40, height: 40, fontSize: 15 }}
                          >
                            {(c.buyerName || '?').slice(0, 1)}
                          </Avatar>
                        </Badge>
                        <ListItemText
                          primary={
                            <Box
                              component="span"
                              sx={{ display: 'flex', justifyContent: 'space-between', gap: 1 }}
                            >
                              <Typography
                                variant="body2"
                                component="span"
                                sx={{ fontWeight: 600, flex: 1 }}
                                noWrap
                              >
                                {c.buyerName || c.buyerId || c.chatId}
                              </Typography>
                              <Typography
                                variant="caption"
                                component="span"
                                color="text.secondary"
                                sx={{ flexShrink: 0 }}
                              >
                                {formatRelative(c.lastMessageAt)}
                              </Typography>
                            </Box>
                          }
                          secondary={
                            <Box component="span" sx={{ display: 'block', mt: 0.25 }}>
                              <Typography
                                variant="caption"
                                component="span"
                                color={c.unreadCount > 0 ? 'text.primary' : 'text.secondary'}
                                sx={{
                                  display: 'block',
                                  fontWeight: c.unreadCount > 0 ? 600 : 400,
                                }}
                                noWrap
                              >
                                {c.lastMessage || '暂无消息'}
                              </Typography>
                              <Typography
                                variant="caption"
                                component="span"
                                color="text.secondary"
                                sx={{ display: 'block', fontSize: 11, mt: 0.25 }}
                                noWrap
                              >
                                {accountName(c.accountId)}
                              </Typography>
                            </Box>
                          }
                        />
                      </ListItemButton>
                    );
                  })}
                </List>
              )}
            </Box>
          </Box>
        )}

        {showChat && (
          <Box sx={{ flex: 1, minWidth: 0, display: 'flex', flexDirection: 'column' }}>
            {selectedId === null ? (
              <EmptyBox
                text="从左侧选择一个会话，开始查看并回复消息"
                icon={<ForumIcon />}
                sx={{ flex: 1 }}
              />
            ) : (
              <>
                <Box
                  sx={{
                    px: 2,
                    py: 1.25,
                    borderBottom: 1,
                    borderColor: 'divider',
                    display: 'flex',
                    alignItems: 'center',
                    gap: 1.5,
                    bgcolor: 'background.paper',
                  }}
                >
                  {isMobile && (
                    <IconButton
                      size="small"
                      onClick={() => setSelectedId(null)}
                      aria-label="返回会话列表"
                    >
                      <ArrowBackIcon fontSize="small" />
                    </IconButton>
                  )}
                  <Avatar
                    src={selected?.buyerAvatarUrl || undefined}
                    sx={{ width: 38, height: 38 }}
                  >
                    {(selected?.buyerName || '?').slice(0, 1)}
                  </Avatar>
                  <Box sx={{ flex: 1, minWidth: 0 }}>
                    <Stack direction="row" spacing={0.75} alignItems="center">
                      <Typography variant="subtitle2" sx={{ fontWeight: 700 }} noWrap>
                        {selected?.buyerName || selected?.buyerId || selected?.chatId}
                      </Typography>
                      {selected?.buyerId && (
                        <Typography variant="caption" color="text.secondary" noWrap>
                          ID: {selected.buyerId}
                        </Typography>
                      )}
                    </Stack>
                    <Stack direction="row" spacing={1} alignItems="center" sx={{ mt: 0.15 }}>
                      <Chip
                        size="small"
                        variant="outlined"
                        label={`账号：${accountName(selected?.accountId)}`}
                        sx={{ height: 20, fontSize: 11 }}
                      />
                      <Typography variant="caption" color="text.secondary" noWrap>
                        chatId：{selected?.chatId}
                      </Typography>
                    </Stack>
                  </Box>
                  <Tooltip title="同步历史消息">
                    <span>
                      <IconButton
                        size="small"
                        onClick={() =>
                          selectedId !== null && syncHistoryMutation.mutate(selectedId)
                        }
                        disabled={selectedId === null || syncHistoryMutation.isPending}
                      >
                        {syncHistoryMutation.isPending ? (
                          <CircularProgress size={16} />
                        ) : (
                          <HistoryIcon fontSize="small" />
                        )}
                      </IconButton>
                    </span>
                  </Tooltip>
                  <Tooltip title="同步买家资料">
                    <span>
                      <IconButton
                        size="small"
                        onClick={() =>
                          selectedId !== null && syncProfileMutation.mutate(selectedId)
                        }
                        disabled={!selected?.buyerId || syncProfileMutation.isPending}
                      >
                        <SyncIcon fontSize="small" />
                      </IconButton>
                    </span>
                  </Tooltip>
                  <Tooltip title="刷新消息">
                    <span>
                      <IconButton
                        size="small"
                        onClick={() => void messagesQuery.refetch()}
                        disabled={messagesQuery.isFetching}
                      >
                        <RefreshIcon fontSize="small" />
                      </IconButton>
                    </span>
                  </Tooltip>
                </Box>

                <Box
                  ref={scrollRef}
                  onScroll={handleScroll}
                  sx={{
                    flex: 1,
                    overflowY: 'auto',
                    p: { xs: 1.5, sm: 2 },
                    bgcolor: 'background.default',
                    backgroundImage:
                      theme.palette.mode === 'dark'
                        ? 'radial-gradient(circle at 20% 0%, rgba(99,102,241,0.08), transparent 45%)'
                        : 'radial-gradient(circle at 20% 0%, rgba(79,70,229,0.06), transparent 45%)',
                  }}
                >
                  {messagesQuery.isLoading ? (
                    <Stack spacing={1.5}>
                      <Skeleton variant="rounded" width="60%" height={44} />
                      <Skeleton variant="rounded" width="45%" height={44} sx={{ ml: 'auto' }} />
                      <Skeleton variant="rounded" width="55%" height={44} />
                    </Stack>
                  ) : messages.length === 0 ? (
                    <EmptyBox
                      text="暂无消息记录，发送一条消息开始对话"
                      icon={<ForumIcon />}
                      sx={{ py: 8 }}
                    />
                  ) : (
                    <Stack spacing={0.4}>
                      {grouped.map((group) => (
                        <Box key={group.key}>
                          <Box sx={{ display: 'flex', justifyContent: 'center', my: 1.5 }}>
                            <Chip
                              size="small"
                              label={group.label}
                              sx={{
                                height: 22,
                                fontSize: 11,
                                bgcolor: 'action.hover',
                                color: 'text.secondary',
                              }}
                            />
                          </Box>
                          {group.items.map((m, idx) => {
                            const out = m.direction === 'out';
                            const prev = idx > 0 ? group.items[idx - 1] : null;
                            const sameGroup =
                              prev &&
                              prev.direction === m.direction &&
                              messageTime(m) - messageTime(prev) < 5 * 60 * 1000;
                            const showAvatar = !out && !sameGroup;
                            return (
                              <Box
                                key={m.id}
                                sx={{
                                  display: 'flex',
                                  justifyContent: out ? 'flex-end' : 'flex-start',
                                  alignItems: 'flex-end',
                                  gap: 1,
                                  mb: sameGroup ? 0.5 : 1.5,
                                }}
                              >
                                {!out && (
                                  <Avatar
                                    src={selected?.buyerAvatarUrl || undefined}
                                    sx={{
                                      width: 30,
                                      height: 30,
                                      fontSize: 12,
                                      visibility: showAvatar ? 'visible' : 'hidden',
                                    }}
                                  >
                                    {(selected?.buyerName || '?').slice(0, 1)}
                                  </Avatar>
                                )}
                                <Box
                                  sx={{
                                    maxWidth: { xs: '80%', md: '68%' },
                                    display: 'flex',
                                    flexDirection: 'column',
                                    alignItems: out ? 'flex-end' : 'flex-start',
                                  }}
                                >
                                  <Box
                                    sx={{
                                      px: 1.75,
                                      py: 1,
                                      borderRadius: out
                                        ? '16px 16px 4px 16px'
                                        : '16px 16px 16px 4px',
                                      bgcolor: out ? 'primary.main' : 'background.paper',
                                      color: out ? 'primary.contrastText' : 'text.primary',
                                      border: out ? 0 : 1,
                                      borderColor: 'divider',
                                      boxShadow: out ? 2 : 0.5,
                                      wordBreak: 'break-word',
                                    }}
                                  >
                                    {m.messageType === 'image' && m.mediaUrl ? (
                                      <Box
                                        component="img"
                                        src={m.mediaUrl}
                                        alt="图片消息"
                                        sx={{
                                          display: 'block',
                                          maxWidth: { xs: 180, sm: 230 },
                                          maxHeight: 260,
                                          borderRadius: 1.25,
                                          objectFit: 'contain',
                                          bgcolor: 'background.default',
                                        }}
                                      />
                                    ) : (
                                      <Typography
                                        variant="body2"
                                        sx={{ whiteSpace: 'pre-wrap', lineHeight: 1.65 }}
                                      >
                                        {m.content}
                                      </Typography>
                                    )}
                                  </Box>
                                  <Stack
                                    direction="row"
                                    spacing={0.5}
                                    alignItems="center"
                                    sx={{ mt: 0.35, px: 0.5 }}
                                  >
                                    <Typography
                                      variant="caption"
                                      color="text.secondary"
                                      sx={{ fontSize: 11 }}
                                    >
                                      {formatClock(messageTime(m))}
                                    </Typography>
                                    {out && (
                                      <>
                                        <CheckCircleIcon
                                          sx={{ fontSize: 11, color: 'success.main' }}
                                        />
                                        <Typography
                                          variant="caption"
                                          color="text.secondary"
                                          sx={{ fontSize: 11 }}
                                        >
                                          已发送
                                        </Typography>
                                      </>
                                    )}
                                  </Stack>
                                </Box>
                              </Box>
                            );
                          })}
                        </Box>
                      ))}
                    </Stack>
                  )}
                </Box>

                {showScroll && (
                  <Fab
                    size="small"
                    color="primary"
                    aria-label="回到底部"
                    onClick={() => {
                      if (scrollRef.current) {
                        scrollRef.current.scrollTop = scrollRef.current.scrollHeight;
                        setShowScroll(false);
                      }
                    }}
                    sx={{ position: 'absolute', bottom: 92, right: 24 }}
                  >
                    <KeyboardArrowDownIcon fontSize="small" />
                  </Fab>
                )}

                <Divider />
                <Box
                  component="form"
                  onSubmit={(e) => {
                    e.preventDefault();
                    send();
                  }}
                  sx={{
                    p: 1.5,
                    display: 'flex',
                    gap: 1.25,
                    alignItems: 'flex-end',
                    bgcolor: 'background.paper',
                  }}
                >
                  <input
                    ref={imageInputRef}
                    type="file"
                    accept="image/*"
                    hidden
                    onChange={handleImagePick}
                  />
                  <Tooltip title="发送图片">
                    <span>
                      <IconButton
                        onClick={pickImage}
                        disabled={sendImageMutation.isPending || selectedId === null}
                        sx={{ mb: 0.25 }}
                      >
                        {sendImageMutation.isPending ? (
                          <CircularProgress size={18} />
                        ) : (
                          <ImageIcon />
                        )}
                      </IconButton>
                    </span>
                  </Tooltip>
                  <TextField
                    size="small"
                    fullWidth
                    multiline
                    maxRows={4}
                    placeholder="输入回复内容，Enter 发送，Shift+Enter 换行..."
                    value={text}
                    onChange={(e) => setText(e.target.value)}
                    onKeyDown={(e) => {
                      if (e.key === 'Enter' && !e.shiftKey) {
                        e.preventDefault();
                        send();
                      }
                    }}
                    sx={{
                      '& .MuiOutlinedInput-root': {
                        borderRadius: 3,
                        bgcolor: 'background.default',
                      },
                    }}
                  />
                  <Button
                    variant="contained"
                    type="submit"
                    endIcon={
                      sendMutation.isPending ? (
                        <CircularProgress size={14} color="inherit" />
                      ) : (
                        <SendIcon />
                      )
                    }
                    disabled={!text.trim() || sendMutation.isPending}
                    sx={{ flexShrink: 0, borderRadius: 2, height: 40 }}
                  >
                    发送
                  </Button>
                </Box>
              </>
            )}
          </Box>
        )}
      </Card>

      <Dialog open={newOpen} onClose={() => setNewOpen(false)} maxWidth="sm" fullWidth>
        <DialogTitle>发起私信</DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ mt: 1 }}>
            <FormControl size="small" fullWidth required>
              <InputLabel>发送账号</InputLabel>
              <Select
                label="发送账号"
                value={newChat.accountId}
                onChange={(e) => setNewChat({ ...newChat, accountId: e.target.value })}
              >
                {accountsQuery.data?.map((a) => (
                  <MenuItem key={a.id} value={a.id}>
                    {a.name}
                  </MenuItem>
                ))}
              </Select>
            </FormControl>
            <TextField
              size="small"
              label="买家 ID"
              required
              placeholder="例如：221xxxxxxx31"
              value={newChat.buyerId}
              onChange={(e) => setNewChat({ ...newChat, buyerId: e.target.value })}
              helperText="对方的闲鱼用户 ID，可去掉 @goofish 后缀"
            />
            <TextField
              size="small"
              label="商品 ID（可选）"
              placeholder="关联商品时可填写"
              value={newChat.itemId}
              onChange={(e) => setNewChat({ ...newChat, itemId: e.target.value })}
            />
            <TextField
              size="small"
              label="首条消息（可选）"
              multiline
              minRows={3}
              maxRows={5}
              value={newChat.text}
              onChange={(e) => setNewChat({ ...newChat, text: e.target.value })}
              placeholder="创建会话后立即发送的消息"
            />
          </Stack>
        </DialogContent>
        <DialogActions sx={{ px: 3, pb: 2.5 }}>
          <Button onClick={() => setNewOpen(false)} disabled={createConversationMutation.isPending}>
            取消
          </Button>
          <Button
            variant="contained"
            onClick={() =>
              createConversationMutation.mutate({
                accountId: newChat.accountId,
                buyerId: newChat.buyerId.trim(),
                itemId: newChat.itemId.trim() || undefined,
                text: newChat.text.trim() || undefined,
              })
            }
            disabled={
              !newChat.accountId || !newChat.buyerId.trim() || createConversationMutation.isPending
            }
            startIcon={
              createConversationMutation.isPending ? (
                <CircularProgress size={14} color="inherit" />
              ) : (
                <AddCommentIcon />
              )
            }
          >
            创建并发送
          </Button>
        </DialogActions>
      </Dialog>
    </Box>
  );
}
