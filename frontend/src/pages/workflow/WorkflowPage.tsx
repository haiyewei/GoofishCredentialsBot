import AccountTreeIcon from '@mui/icons-material/AccountTree';
import AddIcon from '@mui/icons-material/Add';
import DeleteOutlineIcon from '@mui/icons-material/DeleteOutline';
import EditIcon from '@mui/icons-material/Edit';
import HistoryIcon from '@mui/icons-material/History';
import StarIcon from '@mui/icons-material/Star';
import {
  Alert,
  Box,
  Button,
  Card,
  CardActions,
  CardContent,
  Chip,
  CircularProgress,
  Stack,
  Typography,
} from '@mui/material';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { workflowsApi } from '../../api';
import { useDialog } from '../../components/DialogProvider';
import PageHeader from '../../components/PageHeader';
import { formatTime } from '../../components/StatsCard';
import type { Workflow } from '../../types/api';
import ExecutionDrawer from './ExecutionDrawer';
import WorkflowEditor from './WorkflowEditor';

export default function WorkflowPage() {
  const qc = useQueryClient();
  const dialog = useDialog();
  const [editing, setEditing] = useState<Workflow | 'new' | null>(null);
  const [historyWorkflow, setHistoryWorkflow] = useState<Workflow | null>(null);
  const [error, setError] = useState<string | null>(null);

  const {
    data,
    isLoading,
    error: queryError,
  } = useQuery({
    queryKey: ['workflows'],
    queryFn: () => workflowsApi.list().then((r) => r.workflows),
  });

  const invalidate = () => qc.invalidateQueries({ queryKey: ['workflows'] });

  const remove = useMutation({
    mutationFn: (id: number) => workflowsApi.remove(id),
    onSuccess: invalidate,
    onError: (e) => setError(e instanceof Error ? e.message : '删除失败'),
  });

  const setDefault = useMutation({
    mutationFn: (id: number) => workflowsApi.setDefault(id),
    onSuccess: invalidate,
    onError: (e) => setError(e instanceof Error ? e.message : '设置失败'),
  });

  if (editing !== null) {
    return (
      <Box sx={{ height: '100%', minHeight: 0 }}>
        <WorkflowEditor
          key={editing === 'new' ? 'new' : editing.id}
          workflow={editing === 'new' ? null : editing}
          onCancel={() => setEditing(null)}
          onSaved={() => {
            setEditing(null);
            invalidate();
          }}
        />
      </Box>
    );
  }

  return (
    <Box>
      <PageHeader
        title="发货流程"
        actions={
          <Button variant="contained" startIcon={<AddIcon />} onClick={() => setEditing('new')}>
            新建流程
          </Button>
        }
      />
      {error && (
        <Alert severity="error" sx={{ mb: 2 }} onClose={() => setError(null)}>
          {error}
        </Alert>
      )}
      {queryError && <Alert severity="error">{(queryError as Error).message}</Alert>}

      {isLoading ? (
        <Box sx={{ display: 'flex', justifyContent: 'center', py: 8 }}>
          <CircularProgress />
        </Box>
      ) : !data?.length ? (
        <Card variant="outlined" sx={{ py: 8, textAlign: 'center' }}>
          <AccountTreeIcon sx={{ fontSize: 56, opacity: 0.25, mb: 1 }} />
          <Typography color="text.secondary" sx={{ mb: 2 }}>
            暂无发货流程
          </Typography>
          <Button variant="outlined" startIcon={<AddIcon />} onClick={() => setEditing('new')}>
            新建流程
          </Button>
        </Card>
      ) : (
        <Box
          sx={{
            display: 'grid',
            gap: 2.5,
            gridTemplateColumns: { xs: '1fr', md: '1fr 1fr', xl: 'repeat(3, 1fr)' },
          }}
        >
          {data.map((wf) => (
            <Card key={wf.id} variant="outlined" sx={{ display: 'flex', flexDirection: 'column' }}>
              <CardContent sx={{ flex: 1 }}>
                <Stack direction="row" spacing={1} alignItems="center" sx={{ mb: 1 }}>
                  <AccountTreeIcon sx={{ color: 'primary.dark' }} fontSize="small" />
                  <Typography variant="subtitle1" fontWeight={700} sx={{ flex: 1 }} noWrap>
                    {wf.name}
                  </Typography>
                  {wf.isDefault && (
                    <Chip icon={<StarIcon />} label="默认" color="primary" size="small" />
                  )}
                  {!wf.enabled && <Chip label="停用" size="small" />}
                </Stack>
                {wf.description && (
                  <Typography variant="body2" color="text.secondary" sx={{ mb: 1.5 }}>
                    {wf.description}
                  </Typography>
                )}
                <Stack direction="row" spacing={2} color="text.secondary">
                  <Typography variant="caption">
                    {wf.definition?.nodes?.length || 0} 节点
                  </Typography>
                  <Typography variant="caption">
                    {wf.definition?.edges?.length || 0} 连线
                  </Typography>
                  <Typography variant="caption">更新于 {formatTime(wf.updatedAt)}</Typography>
                </Stack>
              </CardContent>
              <CardActions sx={{ justifyContent: 'flex-end', px: 2, pb: 2, flexWrap: 'wrap' }}>
                <Button
                  size="small"
                  startIcon={<HistoryIcon />}
                  onClick={() => setHistoryWorkflow(wf)}
                >
                  记录
                </Button>
                {!wf.isDefault && (
                  <Button
                    size="small"
                    startIcon={<StarIcon />}
                    onClick={() => setDefault.mutate(wf.id)}
                  >
                    设为默认
                  </Button>
                )}
                <Button size="small" startIcon={<EditIcon />} onClick={() => setEditing(wf)}>
                  编辑
                </Button>
                {!wf.isDefault && (
                  <Button
                    size="small"
                    color="error"
                    startIcon={<DeleteOutlineIcon />}
                    onClick={async () => {
                      if (await dialog.confirm('确认删除', `删除流程「${wf.name}」？`)) {
                        remove.mutate(wf.id);
                      }
                    }}
                  >
                    删除
                  </Button>
                )}
              </CardActions>
            </Card>
          ))}
        </Box>
      )}

      {historyWorkflow && (
        <ExecutionDrawer workflow={historyWorkflow} onClose={() => setHistoryWorkflow(null)} />
      )}
    </Box>
  );
}
