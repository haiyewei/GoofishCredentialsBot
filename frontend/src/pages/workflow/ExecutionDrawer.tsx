import {
  Box,
  Button,
  Chip,
  CircularProgress,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  List,
  ListItemButton,
  ListItemText,
  Stack,
  Typography,
} from '@mui/material';
import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { workflowsApi } from '../../api';
import { formatTime } from '../../components/StatsCard';
import type { Workflow } from '../../types/api';

export default function ExecutionDrawer({
  workflow,
  onClose,
}: {
  workflow: Workflow | null;
  onClose: () => void;
}) {
  const [selectedExec, setSelectedExec] = useState<number | null>(null);

  const execs = useQuery({
    queryKey: ['executions', workflow?.id],
    queryFn: () => workflowsApi.executions(workflow!.id, 30).then((r) => r.executions),
    enabled: Boolean(workflow),
  });

  const detail = useQuery({
    queryKey: ['execution-detail', selectedExec],
    queryFn: () => workflowsApi.executionDetail(selectedExec as number),
    enabled: selectedExec !== null,
  });

  return (
    <Dialog open={Boolean(workflow)} onClose={onClose} maxWidth="md" fullWidth>
      <DialogTitle>执行记录 · {workflow?.name}</DialogTitle>
      <DialogContent dividers>
        {execs.isLoading && <CircularProgress size={24} />}
        {execs.data?.length === 0 && (
          <Typography variant="body2" color="text.secondary">
            暂无执行记录
          </Typography>
        )}
        <Stack direction={{ xs: 'column', md: 'row' }} spacing={2} sx={{ minHeight: 320 }}>
          <Box sx={{ width: { xs: '100%', md: 280 }, maxHeight: 420, overflowY: 'auto' }}>
            <List dense disablePadding>
              {execs.data?.map((ex) => (
                <ListItemButton
                  key={ex.id}
                  selected={selectedExec === ex.id}
                  onClick={() => setSelectedExec(ex.id)}
                >
                  <ListItemText
                    primary={`#${ex.id} · 订单 ${ex.orderId}`}
                    secondary={`${ex.status} · ${formatTime(ex.createdAt)}`}
                  />
                </ListItemButton>
              ))}
            </List>
          </Box>
          <Box sx={{ flex: 1, minWidth: 0 }}>
            {detail.isLoading && <CircularProgress size={20} />}
            {detail.data && (
              <>
                <Stack
                  direction="row"
                  spacing={1}
                  alignItems="center"
                  sx={{ mb: 1 }}
                  flexWrap="wrap"
                >
                  <Chip
                    label={detail.data.execution.status}
                    color={
                      detail.data.execution.status === 'completed'
                        ? 'success'
                        : detail.data.execution.status === 'failed'
                          ? 'error'
                          : 'warning'
                    }
                    size="small"
                  />
                  {detail.data.execution.waitingForReply && (
                    <Chip label="等待买家回复" size="small" color="info" />
                  )}
                  {detail.data.execution.lastError && (
                    <Typography variant="body2" color="error">
                      {detail.data.execution.lastError}
                    </Typography>
                  )}
                </Stack>
                <Box sx={{ maxHeight: 360, overflowY: 'auto' }}>
                  {detail.data.steps.map((s) => (
                    <Box
                      key={s.id}
                      sx={{
                        py: 0.75,
                        borderBottom: 1,
                        borderColor: 'divider',
                        display: 'flex',
                        gap: 1,
                        alignItems: 'center',
                      }}
                    >
                      <Typography variant="caption" sx={{ width: 24 }}>
                        {s.seq}
                      </Typography>
                      <Chip
                        size="small"
                        label={s.status}
                        color={
                          s.status === 'failed'
                            ? 'error'
                            : s.status === 'waiting'
                              ? 'info'
                              : 'success'
                        }
                      />
                      <Typography variant="body2">
                        {s.nodeType} ({s.nodeId})
                      </Typography>
                      {s.outputPath && (
                        <Typography variant="caption" color="text.secondary">
                          → {s.outputPath}
                        </Typography>
                      )}
                      {s.errorMessage && (
                        <Typography variant="caption" color="error">
                          {s.errorMessage}
                        </Typography>
                      )}
                    </Box>
                  ))}
                </Box>
              </>
            )}
          </Box>
        </Stack>
      </DialogContent>
      <DialogActions>
        <Button onClick={onClose}>关闭</Button>
      </DialogActions>
    </Dialog>
  );
}
