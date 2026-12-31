import ConfirmationNumberIcon from '@mui/icons-material/ConfirmationNumber';
import Inventory2Icon from '@mui/icons-material/Inventory2';
import {
  Alert,
  Box,
  Button,
  Card,
  CardContent,
  CircularProgress,
  FormControl,
  InputLabel,
  MenuItem,
  Select,
  Stack,
  Typography,
} from '@mui/material';
import { useQuery } from '@tanstack/react-query';
import { useEffect, useMemo, useState } from 'react';
import { Link as RouterLink } from 'react-router-dom';
import { autoSellApi } from '../../api';
import PageHeader from '../../components/PageHeader';
import StatsCard, { EmptyBox } from '../../components/StatsCard';
import StockManager from '../../components/StockManager';

export default function CardsPage() {
  const [selectedId, setSelectedId] = useState<number | null>(null);

  const rulesQuery = useQuery({
    queryKey: ['autosell'],
    queryFn: () => autoSellApi.list().then((r) => r.rules),
  });

  const stockRules = useMemo(
    () => (rulesQuery.data || []).filter((r) => r.deliveryType === 'stock'),
    [rulesQuery.data],
  );

  useEffect(() => {
    if (stockRules.length === 0) {
      if (selectedId !== null) setSelectedId(null);
      return;
    }
    if (selectedId === null || !stockRules.some((r) => r.id === selectedId)) {
      setSelectedId(stockRules[0].id);
    }
  }, [stockRules, selectedId]);

  const selected = stockRules.find((r) => r.id === selectedId) || null;
  const totalAvailable = stockRules.reduce((sum, r) => sum + (r.stockStats?.available || 0), 0);
  const totalUsed = stockRules.reduce((sum, r) => sum + (r.stockStats?.used || 0), 0);

  return (
    <Box>
      <PageHeader
        title="卡密库存"
        actions={
          <Button component={RouterLink} to="/autosell" variant="outlined">
            管理发货规则
          </Button>
        }
      />

      {rulesQuery.isError && (
        <Alert severity="error" sx={{ mb: 2 }}>
          {(rulesQuery.error as Error).message}
        </Alert>
      )}

      <Box
        sx={{
          display: 'grid',
          gap: 2.5,
          gridTemplateColumns: { xs: 'repeat(2, minmax(0, 1fr))', md: 'repeat(3, minmax(0, 1fr))' },
          mb: 3.5,
          '& > :nth-child(3)': { gridColumn: { xs: '1 / -1', md: 'auto' } },
        }}
      >
        <StatsCard
          label="库存规则"
          value={stockRules.length}
          icon={<ConfirmationNumberIcon />}
          accent="#d4a900"
        />
        <StatsCard
          label="可用卡密"
          value={totalAvailable}
          icon={<Inventory2Icon />}
          accent="#16a34a"
        />
        <StatsCard
          label="已用卡密"
          value={totalUsed}
          icon={<ConfirmationNumberIcon />}
          accent="#64748b"
        />
      </Box>

      {rulesQuery.isLoading ? (
        <Box sx={{ display: 'flex', justifyContent: 'center', py: 8 }}>
          <CircularProgress />
        </Box>
      ) : stockRules.length === 0 ? (
        <Card>
          <EmptyBox
            text="暂无库存发货规则"
            icon={<ConfirmationNumberIcon />}
            action={
              <Button variant="contained" component={RouterLink} to="/autosell">
                去创建规则
              </Button>
            }
          />
        </Card>
      ) : (
        <>
          <Card sx={{ mb: 2 }}>
            <CardContent
              sx={{
                display: 'flex',
                flexDirection: { xs: 'column', sm: 'row' },
                gap: 1.5,
                alignItems: { xs: 'stretch', sm: 'center' },
                p: { xs: 1.5, sm: 2 },
              }}
            >
              <FormControl size="small" sx={{ flex: 1, maxWidth: { sm: 460 } }}>
                <InputLabel>库存规则</InputLabel>
                <Select
                  label="库存规则"
                  value={selectedId ?? ''}
                  onChange={(e) => setSelectedId(Number(e.target.value))}
                >
                  {stockRules.map((r) => (
                    <MenuItem key={r.id} value={r.id}>
                      {r.name}（可用 {r.stockStats?.available || 0} / 总计{' '}
                      {r.stockStats?.total || 0}）
                    </MenuItem>
                  ))}
                </Select>
              </FormControl>
              {selected && (
                <Typography variant="caption" color="text.secondary">
                  触发时机：{selected.triggerOn === 'paid' ? '已付款 / 待发货' : '已确认收货'} ·
                  优先级：{selected.priority}
                </Typography>
              )}
            </CardContent>
          </Card>

          {selected && (
            <Card>
              <CardContent sx={{ p: { xs: 1.5, sm: 2.5 } }}>
                <Stack direction="row" spacing={1} alignItems="center" sx={{ mb: 2 }}>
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
                    <ConfirmationNumberIcon fontSize="small" />
                  </Box>
                  <Typography variant="subtitle1" sx={{ fontWeight: 700 }}>
                    {selected.name}
                  </Typography>
                </Stack>
                <StockManager rule={selected} />
              </CardContent>
            </Card>
          )}
        </>
      )}
    </Box>
  );
}
