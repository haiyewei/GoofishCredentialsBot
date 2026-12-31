import { Box, Typography } from '@mui/material';
import { Handle, type NodeProps, Position } from '@xyflow/react';
import type { WorkflowFlowNode } from './converter';
import { NODE_TYPE_META } from './nodeTypes';

export default function WorkflowNode({ data, selected }: NodeProps<WorkflowFlowNode>) {
  const meta = NODE_TYPE_META[data.nodeType] || NODE_TYPE_META.delivery;
  const outputs = meta.outputs;
  const cfg = data.config || {};

  return (
    <Box
      sx={{
        width: 200,
        minHeight: 68,
        borderRadius: 2,
        border: '2px solid',
        borderColor: selected ? 'primary.main' : meta.color,
        bgcolor: 'background.paper',
        boxShadow: selected ? 4 : 1,
        overflow: 'hidden',
      }}
    >
      {meta.inputs > 0 && (
        <Handle
          type="target"
          position={Position.Left}
          id="input_1"
          style={{ width: 10, height: 10, background: meta.color, border: '2px solid #fff' }}
        />
      )}
      <Box
        sx={{
          px: 1.25,
          py: 0.4,
          bgcolor: meta.color,
          color: '#fff',
          display: 'flex',
          justifyContent: 'space-between',
        }}
      >
        <Typography variant="caption" sx={{ fontWeight: 700 }}>
          {meta.label}
        </Typography>
        {data.nodeType === 'trigger' && (
          <Typography variant="caption" sx={{ opacity: 0.85 }}>
            START
          </Typography>
        )}
      </Box>
      <Box sx={{ px: 1.25, py: 0.85 }}>
        <Typography variant="body2" sx={{ fontWeight: 600 }} noWrap title={data.label}>
          {data.label || meta.label}
        </Typography>
        {data.nodeType === 'condition' && (
          <Typography variant="caption" color="text.secondary" noWrap display="block">
            {String(cfg.expression || '未配置表达式')}
          </Typography>
        )}
        {data.nodeType === 'delay' && (
          <Typography variant="caption" color="text.secondary">
            {cfg.delayMode === 'random'
              ? `随机 ${cfg.delayMinMs ?? 0}~${cfg.delayMaxMs ?? 10000}ms`
              : `延迟 ${cfg.delayMs ?? 0}ms`}
          </Typography>
        )}
        {data.nodeType === 'autoreply' && (
          <Typography variant="caption" color="text.secondary" noWrap display="block">
            关键词: {((cfg.keywords as string[]) || []).join(',') || '默认'}
          </Typography>
        )}
        {data.nodeType === 'notify' && (
          <Typography variant="caption" color="text.secondary" noWrap display="block">
            {String(cfg.message || '未配置通知内容')}
          </Typography>
        )}
      </Box>
      {outputs.map((out, index) => {
        const top = outputs.length === 1 ? '50%' : `${((index + 1) / (outputs.length + 1)) * 100}%`;
        return (
          <Handle
            key={out.key}
            type="source"
            position={Position.Right}
            id={out.key}
            style={{ top, width: 10, height: 10, background: meta.color, border: '2px solid #fff' }}
          />
        );
      })}
    </Box>
  );
}
