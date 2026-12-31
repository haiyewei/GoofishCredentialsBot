import ArticleIcon from '@mui/icons-material/Article';
import RefreshIcon from '@mui/icons-material/Refresh';
import {
  Alert,
  Box,
  Button,
  Card,
  Chip,
  FormControl,
  InputLabel,
  MenuItem,
  Select,
  Stack,
  TextField,
} from '@mui/material';
import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { logsApi } from '../../api';
import PageHeader from '../../components/PageHeader';
import { EmptyBox } from '../../components/StatsCard';

function lineColor(line: string): string {
  if (line.includes('ERROR')) return '#f87171';
  if (line.includes('WARN')) return '#fbbf24';
  if (line.includes('INFO')) return '#60a5fa';
  if (line.includes('DEBUG')) return '#94a3b8';
  return 'text.primary';
}

export default function LogsPage() {
  const [file, setFile] = useState('');
  const [level, setLevel] = useState('');
  const [keyword, setKeyword] = useState('');
  const [params, setParams] = useState({ file: '', level: '', keyword: '' });

  const logsQuery = useQuery({
    queryKey: ['logs', params],
    queryFn: () => logsApi.list({ ...params, limit: 1000 }),
    refetchInterval: 10000,
  });

  const files = logsQuery.data?.files || [];
  const lines = logsQuery.data?.lines || [];

  return (
    <Box>
      <PageHeader
        title="日志审计"
        actions={
          <Button
            variant="outlined"
            size="small"
            startIcon={<RefreshIcon />}
            onClick={() => setParams({ file, level, keyword })}
          >
            刷新
          </Button>
        }
      />
      {logsQuery.isError && <Alert severity="error">{(logsQuery.error as Error).message}</Alert>}

      <Card sx={{ mb: 2.5 }}>
        <Stack
          direction={{ xs: 'column', md: 'row' }}
          spacing={1.5}
          sx={{ p: 1.5 }}
          alignItems={{ xs: 'stretch', md: 'center' }}
        >
          <FormControl size="small" sx={{ minWidth: 220 }}>
            <InputLabel>日志文件</InputLabel>
            <Select label="日志文件" value={file} onChange={(e) => setFile(e.target.value)}>
              <MenuItem value="">最新文件</MenuItem>
              {files.map((f) => (
                <MenuItem key={f.name} value={f.name}>
                  {f.name} ({(f.size / 1024).toFixed(1)} KB)
                </MenuItem>
              ))}
            </Select>
          </FormControl>
          <FormControl size="small" sx={{ minWidth: 120 }}>
            <InputLabel>级别</InputLabel>
            <Select label="级别" value={level} onChange={(e) => setLevel(e.target.value)}>
              <MenuItem value="">全部</MenuItem>
              <MenuItem value="ERROR">ERROR</MenuItem>
              <MenuItem value="WARN">WARN</MenuItem>
              <MenuItem value="INFO">INFO</MenuItem>
              <MenuItem value="DEBUG">DEBUG</MenuItem>
            </Select>
          </FormControl>
          <TextField
            label="关键字过滤"
            size="small"
            value={keyword}
            onChange={(e) => setKeyword(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') setParams({ file, level, keyword });
            }}
            sx={{ flex: 1, maxWidth: 320 }}
          />
          <Box sx={{ flex: 1 }} />
          <Stack direction="row" spacing={1} alignItems="center">
            <Chip size="small" variant="outlined" label={`${lines.length} 行`} />
            <Chip size="small" variant="outlined" label={`${files.length} 个文件`} />
          </Stack>
        </Stack>
      </Card>

      <Box
        sx={{
          border: 1,
          borderColor: 'divider',
          borderRadius: 2.5,
          bgcolor: 'background.paper',
          overflow: 'hidden',
        }}
      >
        {logsQuery.isLoading ? (
          <EmptyBox text="加载中..." />
        ) : lines.length === 0 ? (
          <EmptyBox text="暂无日志" icon={<ArticleIcon />} />
        ) : (
          <Box
            sx={{
              p: 1.5,
              maxHeight: '65vh',
              overflowY: 'auto',
              fontFamily: 'ui-monospace, SFMono-Regular, Menlo, Consolas, monospace',
              fontSize: 12,
              lineHeight: 1.7,
            }}
          >
            {lines.map((line) => (
              <Box
                key={`${line.length}-${line}`}
                sx={{
                  whiteSpace: 'pre-wrap',
                  overflowWrap: 'anywhere',
                  color: lineColor(line),
                  px: 1,
                  borderRadius: 1,
                  '&:hover': { bgcolor: 'action.hover' },
                }}
              >
                {line}
              </Box>
            ))}
          </Box>
        )}
      </Box>
    </Box>
  );
}
