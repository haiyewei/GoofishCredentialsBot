import {
  Alert,
  Box,
  Button,
  Chip,
  Divider,
  FormControl,
  FormHelperText,
  InputLabel,
  MenuItem,
  Select,
  Stack,
  TextField,
  Typography,
} from '@mui/material';
import { useState } from 'react';
import type { WorkflowFlowNode } from './converter';
import {
  CONDITION_TEMPLATES,
  DELAY_MODES,
  defaultConfigFor,
  MATCH_MODES,
  NODE_TYPE_META,
  NODE_TYPE_ORDER,
  SHIP_MODES,
} from './nodeTypes';

interface Props {
  node: WorkflowFlowNode | null;
  onChangeName: (name: string) => void;
  onChangeType: (type: string) => void;
  onConfigChange: (patch: Record<string, unknown>) => void;
}

export default function NodeConfigPanel({
  node,
  onChangeName,
  onChangeType,
  onConfigChange,
}: Props) {
  const [keywordsText, setKeywordsText] = useState(() =>
    ((node?.data.config.keywords as string[]) || []).join(','),
  );

  if (!node) {
    return (
      <Box sx={{ p: 2 }}>
        <Typography variant="body2" color="text.secondary">
          点击画布中的节点以编辑配置；拖拽节点右侧圆点进行连线。
        </Typography>
      </Box>
    );
  }

  const data = node.data;
  const meta = NODE_TYPE_META[data.nodeType] || NODE_TYPE_META.delivery;
  const cfg = data.config || {};

  return (
    <Stack spacing={2} sx={{ p: 2 }}>
      <Stack direction="row" spacing={1} alignItems="center">
        <Box sx={{ width: 10, height: 10, borderRadius: '50%', bgcolor: meta.color }} />
        <Typography variant="subtitle2" sx={{ fontWeight: 700 }}>
          节点配置
        </Typography>
        <Chip label={data.nodeType} size="small" variant="outlined" />
      </Stack>
      <Divider />

      <TextField
        label="节点名称"
        size="small"
        fullWidth
        value={data.label}
        onChange={(e) => onChangeName(e.target.value)}
      />

      <FormControl size="small" fullWidth>
        <InputLabel id="node-type-label">节点类型</InputLabel>
        <Select
          labelId="node-type-label"
          label="节点类型"
          value={data.nodeType}
          onChange={(e) => onChangeType(e.target.value as string)}
        >
          <MenuItem value="trigger">触发</MenuItem>
          {NODE_TYPE_ORDER.map((t) => (
            <MenuItem key={t} value={t}>
              {NODE_TYPE_META[t].label}
            </MenuItem>
          ))}
        </Select>
        <FormHelperText>{meta.desc}</FormHelperText>
      </FormControl>

      {data.nodeType === 'delivery' && (
        <Alert severity="info" variant="outlined">
          发送发货内容给买家；内容由自动发货规则决定（固定文本 / 库存 / API 取货）。
        </Alert>
      )}

      {data.nodeType === 'ship' && (
        <FormControl size="small" fullWidth>
          <InputLabel id="ship-mode-label">发货方式</InputLabel>
          <Select
            labelId="ship-mode-label"
            label="发货方式"
            value={(cfg.deliveryMode as string) || 'virtual'}
            onChange={(e) => onConfigChange({ deliveryMode: e.target.value })}
          >
            {SHIP_MODES.map((m) => (
              <MenuItem key={m.value} value={m.value}>
                {m.label}
              </MenuItem>
            ))}
          </Select>
          <FormHelperText>
            {SHIP_MODES.find((m) => m.value === ((cfg.deliveryMode as string) || 'virtual'))?.desc}
          </FormHelperText>
        </FormControl>
      )}

      {data.nodeType === 'condition' && (
        <>
          <TextField
            label="条件表达式"
            size="small"
            fullWidth
            multiline
            minRows={3}
            placeholder="例如: order.price > 100"
            value={(cfg.expression as string) || ''}
            onChange={(e) => onConfigChange({ expression: e.target.value })}
          />
          <Box>
            <Typography variant="caption" color="text.secondary">
              快速插入：
            </Typography>
            <Stack direction="row" flexWrap="wrap" gap={0.75} sx={{ mt: 0.75 }}>
              {CONDITION_TEMPLATES.map((tpl) => (
                <Chip
                  key={tpl.label}
                  label={tpl.label}
                  size="small"
                  onClick={() => onConfigChange({ expression: tpl.expr })}
                />
              ))}
            </Stack>
          </Box>
          <Alert severity="info" variant="outlined">
            支持 order.price / order.quantity / order.goodsName / order.goodsId / order.buyerNick /
            order.status 的比较与 includes() 条件。
          </Alert>
        </>
      )}

      {data.nodeType === 'delay' && (
        <>
          <FormControl size="small" fullWidth>
            <InputLabel id="delay-mode-label">延迟模式</InputLabel>
            <Select
              labelId="delay-mode-label"
              label="延迟模式"
              value={(cfg.delayMode as string) || 'fixed'}
              onChange={(e) => onConfigChange({ delayMode: e.target.value })}
            >
              {DELAY_MODES.map((m) => (
                <MenuItem key={m.value} value={m.value}>
                  {m.label}
                </MenuItem>
              ))}
            </Select>
          </FormControl>
          {((cfg.delayMode as string) || 'fixed') === 'fixed' ? (
            <TextField
              label="延迟时间（毫秒）"
              size="small"
              type="number"
              fullWidth
              value={Number(cfg.delayMs ?? 0)}
              onChange={(e) =>
                onConfigChange({ delayMs: Math.max(0, Number(e.target.value) || 0) })
              }
            />
          ) : (
            <Stack direction="row" spacing={1.5}>
              <TextField
                label="最短（ms）"
                size="small"
                type="number"
                fullWidth
                value={Number(cfg.delayMinMs ?? 0)}
                onChange={(e) =>
                  onConfigChange({ delayMinMs: Math.max(0, Number(e.target.value) || 0) })
                }
              />
              <TextField
                label="最长（ms）"
                size="small"
                type="number"
                fullWidth
                value={Number(cfg.delayMaxMs ?? 10000)}
                onChange={(e) =>
                  onConfigChange({ delayMaxMs: Math.max(1, Number(e.target.value) || 0) })
                }
              />
            </Stack>
          )}
        </>
      )}

      {data.nodeType === 'autoreply' && (
        <>
          <TextField
            label="发送消息"
            size="small"
            fullWidth
            multiline
            minRows={2}
            placeholder="请回复「确认」继续发货"
            value={(cfg.promptMessage as string) || ''}
            onChange={(e) => onConfigChange({ promptMessage: e.target.value })}
          />
          <TextField
            label="确认关键词（逗号分隔）"
            size="small"
            fullWidth
            placeholder="确认,同意,好的,收到"
            value={keywordsText}
            onChange={(e) => {
              const value = e.target.value;
              setKeywordsText(value);
              onConfigChange({
                keywords: value
                  .split(',')
                  .map((s) => s.trim())
                  .filter(Boolean),
              });
            }}
          />
          <FormControl size="small" fullWidth>
            <InputLabel id="match-mode-label">匹配模式</InputLabel>
            <Select
              labelId="match-mode-label"
              label="匹配模式"
              value={(cfg.matchMode as string) || 'contains'}
              onChange={(e) => onConfigChange({ matchMode: e.target.value })}
            >
              {MATCH_MODES.map((m) => (
                <MenuItem key={m.value} value={m.value}>
                  {m.label}
                </MenuItem>
              ))}
            </Select>
            <FormHelperText>
              {(cfg.matchMode as string) === 'exact'
                ? '回复内容必须完全等于关键词'
                : '回复内容包含关键词即可（关键词任一命中）'}
            </FormHelperText>
          </FormControl>
        </>
      )}

      {data.nodeType === 'notify' && (
        <TextField
          label="通知消息"
          size="small"
          fullWidth
          multiline
          minRows={2}
          placeholder="输入通知内容"
          value={(cfg.message as string) || ''}
          onChange={(e) => onConfigChange({ message: e.target.value })}
        />
      )}

      {(data.nodeType === 'trigger' ||
        data.nodeType === 'delivery' ||
        data.nodeType === 'ship') && (
        <Button
          variant="outlined"
          size="small"
          onClick={() => onConfigChange(defaultConfigFor(data.nodeType))}
        >
          重置默认配置
        </Button>
      )}
    </Stack>
  );
}
