import Inventory2Icon from '@mui/icons-material/Inventory2';
import {
  Alert,
  Box,
  Button,
  Card,
  CardContent,
  FormControl,
  InputLabel,
  MenuItem,
  Select,
  Skeleton,
  Stack,
  TextField,
  Typography,
} from '@mui/material';
import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { accountsApi } from '../../api';
import PageHeader from '../../components/PageHeader';
import { EmptyBox } from '../../components/StatsCard';

export default function GoodsPage() {
  const [accountId, setAccountId] = useState('');
  const [page, setPage] = useState(1);
  const [submitted, setSubmitted] = useState(false);

  const accounts = useQuery({
    queryKey: ['accounts'],
    queryFn: () => accountsApi.list().then((r) => r.accounts),
  });

  const goodsQuery = useQuery({
    queryKey: ['goods', accountId, page],
    queryFn: () => accountsApi.goods(accountId, page).then((r) => r.goods),
    enabled: submitted && Boolean(accountId),
  });

  return (
    <Box>
      <PageHeader title="商品管理" />

      <Card sx={{ mb: 2 }}>
        <Stack
          direction={{ xs: 'column', sm: 'row' }}
          spacing={1.5}
          sx={{ p: { xs: 1.5, sm: 2 } }}
          alignItems={{ xs: 'stretch', sm: 'center' }}
        >
          <FormControl size="small" sx={{ width: { xs: '100%', sm: 260 }, flexShrink: 0 }}>
            <InputLabel>账号</InputLabel>
            <Select label="账号" value={accountId} onChange={(e) => setAccountId(e.target.value)}>
              <MenuItem value="">请选择账号</MenuItem>
              {accounts.data?.map((a) => (
                <MenuItem key={a.id} value={a.id}>
                  {a.name}
                </MenuItem>
              ))}
            </Select>
          </FormControl>
          <Stack direction="row" spacing={1.5} sx={{ flex: 1 }}>
            <TextField
              label="页码"
              size="small"
              type="number"
              value={page}
              onChange={(e) => setPage(Math.max(1, Number(e.target.value) || 1))}
              sx={{ width: 92, flexShrink: 0 }}
            />
            <Button
              variant="contained"
              disabled={!accountId || goodsQuery.isFetching}
              onClick={() => {
                setSubmitted(true);
                goodsQuery.refetch();
              }}
              sx={{ flex: 1, minWidth: 0 }}
            >
              {goodsQuery.isFetching ? '查询中...' : '查询商品'}
            </Button>
          </Stack>
        </Stack>
      </Card>

      {goodsQuery.isError && (
        <Alert severity="error" sx={{ mb: 2 }}>
          {(goodsQuery.error as Error).message}
        </Alert>
      )}

      {goodsQuery.isFetching && (
        <Box
          sx={{
            display: 'grid',
            gap: 2,
            gridTemplateColumns: { xs: '1fr', sm: '1fr 1fr', md: 'repeat(3, 1fr)' },
          }}
        >
          {[0, 1, 2].map((i) => (
            <Card key={i}>
              <CardContent sx={{ display: 'flex', gap: 1.5, alignItems: 'center' }}>
                <Skeleton variant="rounded" width={64} height={64} />
                <Box sx={{ flex: 1 }}>
                  <Skeleton width="80%" height={20} />
                  <Skeleton width="40%" height={18} />
                  <Skeleton width="55%" height={16} />
                </Box>
              </CardContent>
            </Card>
          ))}
        </Box>
      )}

      {!submitted && (
        <Card>
          <EmptyBox text="选择账号后查询该账号发布的商品" icon={<Inventory2Icon />} />
        </Card>
      )}

      {submitted && goodsQuery.data && !goodsQuery.isFetching && (
        <>
          {goodsQuery.data.items.length === 0 ? (
            <Card>
              <EmptyBox text="该账号暂无商品" icon={<Inventory2Icon />} />
            </Card>
          ) : (
            <Box
              sx={{
                display: 'grid',
                gap: 2,
                gridTemplateColumns: { xs: '1fr', sm: '1fr 1fr', md: 'repeat(3, 1fr)' },
              }}
            >
              {goodsQuery.data.items.map((item) => (
                <Card
                  key={item.itemId || item.title}
                  sx={{
                    transition: 'border-color .15s ease, transform .15s ease',
                    '&:hover': { borderColor: 'primary.main', transform: 'translateY(-1px)' },
                  }}
                >
                  <CardContent sx={{ display: 'flex', gap: 1.5, p: { xs: 1.5, sm: 2 } }}>
                    {item.imageUrl ? (
                      <Box
                        component="img"
                        src={item.imageUrl}
                        alt=""
                        sx={{
                          width: 68,
                          height: 68,
                          objectFit: 'cover',
                          borderRadius: 1.5,
                          flexShrink: 0,
                          bgcolor: 'action.hover',
                        }}
                      />
                    ) : (
                      <Box
                        sx={{
                          width: 68,
                          height: 68,
                          borderRadius: 1.5,
                          flexShrink: 0,
                          bgcolor: 'action.hover',
                          display: 'flex',
                          alignItems: 'center',
                          justifyContent: 'center',
                          color: 'text.secondary',
                        }}
                      >
                        <Inventory2Icon fontSize="small" />
                      </Box>
                    )}
                    <Box sx={{ minWidth: 0, flex: 1 }}>
                      <Typography
                        variant="body2"
                        sx={{ fontWeight: 600, mb: 0.5 }}
                        noWrap
                        title={item.title}
                      >
                        {item.title || '未命名商品'}
                      </Typography>
                      <Typography variant="body2" sx={{ fontWeight: 700 }}>
                        {item.price || '-'}
                      </Typography>
                      <Typography variant="caption" color="text.secondary" noWrap display="block">
                        ID: {item.itemId}
                      </Typography>
                    </Box>
                  </CardContent>
                </Card>
              ))}
            </Box>
          )}
          <Stack
            direction="row"
            justifyContent="space-between"
            alignItems="center"
            sx={{ mt: 2, flexWrap: 'wrap', gap: 1 }}
          >
            <Typography variant="caption" color="text.secondary">
              共 {goodsQuery.data.totalCount} 件，当前第 {page} 页
            </Typography>
            <Stack direction="row" spacing={1}>
              <Button
                size="small"
                variant="outlined"
                disabled={page <= 1}
                onClick={() => setPage((p) => Math.max(1, p - 1))}
              >
                上一页
              </Button>
              <Button
                size="small"
                variant="outlined"
                disabled={!goodsQuery.data.nextPage}
                onClick={() => setPage((p) => p + 1)}
              >
                下一页
              </Button>
            </Stack>
          </Stack>
        </>
      )}
    </Box>
  );
}
