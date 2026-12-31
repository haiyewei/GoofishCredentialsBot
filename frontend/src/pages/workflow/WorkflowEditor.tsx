import AddIcon from '@mui/icons-material/Add';
import ArrowBackIcon from '@mui/icons-material/ArrowBack';
import DeleteOutlineIcon from '@mui/icons-material/DeleteOutline';
import DownloadIcon from '@mui/icons-material/Download';
import FitScreenIcon from '@mui/icons-material/FitScreen';
import SaveIcon from '@mui/icons-material/Save';
import UploadIcon from '@mui/icons-material/Upload';
import {
  Alert,
  AppBar,
  Box,
  Button,
  Checkbox,
  CircularProgress,
  Divider,
  Drawer,
  FormControlLabel,
  Menu,
  MenuItem,
  Paper,
  TextField,
  Toolbar,
  useMediaQuery,
  useTheme,
} from '@mui/material';
import {
  addEdge,
  Background,
  BackgroundVariant,
  type Connection,
  Controls,
  type Edge,
  MarkerType,
  MiniMap,
  ReactFlow,
  ReactFlowProvider,
  useEdgesState,
  useNodesState,
} from '@xyflow/react';
import { useMemo, useRef, useState } from 'react';
import '@xyflow/react/dist/style.css';

import { workflowsApi } from '../../api';
import type { Workflow, WorkflowDefinition } from '../../types/api';
import {
  createDefaultDefinition,
  createFlowNode,
  definitionToFlow,
  flowToDefinition,
  relayout,
  type WorkflowFlowNode,
} from './converter';
import NodeConfigPanel from './NodeConfigPanel';
import { defaultConfigFor, NODE_TYPE_META, NODE_TYPE_ORDER } from './nodeTypes';
import WorkflowNode from './WorkflowNode';
import { validateWorkflow } from './workflowValidate';

const nodeTypes = { workflow: WorkflowNode };
const EDGE_STYLE = { stroke: '#64748b', strokeWidth: 2 };
const EDGE_MARKER = { type: MarkerType.ArrowClosed, color: '#64748b' };

interface EditorProps {
  workflow: Workflow | null;
  onCancel: () => void;
  onSaved: () => void;
}

function WorkflowEditorInner({ workflow, onCancel, onSaved }: EditorProps) {
  const theme = useTheme();
  const isMobile = useMediaQuery(theme.breakpoints.down('md'));
  const fileInputRef = useRef<HTMLInputElement>(null);

  const initial = useMemo(
    () => definitionToFlow(workflow?.definition || createDefaultDefinition()),
    [workflow?.definition],
  );
  const [nodes, setNodes, onNodesChange] = useNodesState<WorkflowFlowNode>(initial.nodes);
  const [edges, setEdges, onEdgesChange] = useEdgesState<Edge>(initial.edges);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [name, setName] = useState(workflow?.name || '');
  const [description, setDescription] = useState(workflow?.description || '');
  const [isDefault, setIsDefault] = useState(workflow?.isDefault || false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const [addAnchor, setAddAnchor] = useState<HTMLElement | null>(null);

  const selectedNode = useMemo(
    () => nodes.find((n) => n.id === selectedId) || null,
    [nodes, selectedId],
  );

  const onConnect = (params: Connection) => {
    const target = nodes.find((n) => n.id === params.target);
    if (target?.data.nodeType === 'trigger') {
      setError('触发节点不能作为连线目标');
      return;
    }
    if (!params.source || !params.target) return;
    setEdges((eds) =>
      addEdge(
        {
          ...params,
          sourceHandle: params.sourceHandle || 'output_1',
          targetHandle: params.targetHandle || 'input_1',
          type: 'smoothstep',
          style: EDGE_STYLE,
          markerEnd: EDGE_MARKER,
        },
        eds,
      ),
    );
  };

  const addNode = (type: string) => {
    const selected = nodes.find((n) => n.id === selectedId);
    const sameTypeCount = nodes.filter((n) => n.data.nodeType === type).length;
    const position = selected
      ? { x: selected.position.x + 280, y: selected.position.y + (sameTypeCount % 3) * 110 }
      : { x: 140 + sameTypeCount * 40, y: 160 + sameTypeCount * 50 };
    const newNode = createFlowNode(type, position);
    setNodes((nds) => [...nds, newNode]);
    setSelectedId(newNode.id);
    setAddAnchor(null);

    if (selected) {
      const selectedMeta = NODE_TYPE_META[selected.data.nodeType];
      const used = edges
        .filter((e) => e.source === selected.id)
        .map((e) => e.sourceHandle || 'output_1');
      const free = selectedMeta.outputs.find((o) => !used.includes(o.key));
      if (free && selected.data.nodeType !== 'ship') {
        setEdges((eds) =>
          addEdge(
            {
              source: selected.id,
              sourceHandle: free.key,
              target: newNode.id,
              targetHandle: 'input_1',
              type: 'smoothstep',
              style: EDGE_STYLE,
              markerEnd: EDGE_MARKER,
            },
            eds,
          ),
        );
      } else if (free) {
        setEdges((eds) =>
          addEdge(
            {
              source: selected.id,
              sourceHandle: free.key,
              target: newNode.id,
              targetHandle: 'input_1',
              type: 'smoothstep',
              style: EDGE_STYLE,
              markerEnd: EDGE_MARKER,
            },
            eds,
          ),
        );
      }
    }
  };

  const updateSelected = (
    updater: (data: WorkflowFlowNode['data']) => WorkflowFlowNode['data'],
  ) => {
    if (!selectedId) return;
    setNodes((nds) => nds.map((n) => (n.id === selectedId ? { ...n, data: updater(n.data) } : n)));
  };

  const deleteSelected = () => {
    if (!selectedId) return;
    const node = nodes.find((n) => n.id === selectedId);
    if (node?.data.nodeType === 'trigger') {
      setError('不能删除触发节点');
      return;
    }
    setNodes((nds) => nds.filter((n) => n.id !== selectedId));
    setEdges((eds) => eds.filter((e) => e.source !== selectedId && e.target !== selectedId));
    setSelectedId(null);
  };

  const save = async () => {
    setError(null);
    setSuccess(null);
    if (!name.trim()) {
      setError('请输入流程名称');
      return;
    }
    const definition: WorkflowDefinition = flowToDefinition(nodes, edges);
    const errors = validateWorkflow(definition);
    if (errors.length > 0) {
      setError(errors.join('；'));
      return;
    }
    setSaving(true);
    try {
      if (workflow?.id) {
        await workflowsApi.update(workflow.id, {
          name: name.trim(),
          description: description.trim(),
          definition,
          isDefault,
        });
      } else {
        await workflowsApi.create({
          name: name.trim(),
          description: description.trim(),
          definition,
          isDefault,
        });
      }
      setSuccess('保存成功');
      onSaved();
    } catch (e) {
      setError(e instanceof Error ? e.message : '保存流程失败');
    } finally {
      setSaving(false);
    }
  };

  const validateNow = () => {
    const errors = validateWorkflow(flowToDefinition(nodes, edges));
    if (errors.length === 0) {
      setError(null);
      setSuccess('流程校验通过');
    } else {
      setSuccess(null);
      setError(errors.join('；'));
    }
  };

  const exportJson = () => {
    const definition = flowToDefinition(nodes, edges);
    const payload = {
      name: name || '未命名流程',
      description,
      definition,
      exportTime: new Date().toISOString(),
      version: '2.0',
    };
    const blob = new Blob([JSON.stringify(payload, null, 2)], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `${name || 'workflow'}_${Date.now()}.json`;
    a.click();
    URL.revokeObjectURL(url);
  };

  const importJson = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    try {
      const parsed = JSON.parse(await file.text()) as {
        name?: string;
        description?: string;
        definition?: WorkflowDefinition;
      };
      if (!parsed.definition || !Array.isArray(parsed.definition.nodes)) {
        throw new Error('无效的工作流文件：缺少 definition');
      }
      if (parsed.name) setName(parsed.name);
      if (parsed.description !== undefined) setDescription(parsed.description);
      const flow = definitionToFlow(parsed.definition);
      setNodes(flow.nodes);
      setEdges(flow.edges);
      setSelectedId(null);
      setSuccess('工作流导入成功');
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : '导入失败，请检查文件格式');
    } finally {
      e.target.value = '';
    }
  };

  const configPanel = (
    <NodeConfigPanel
      key={selectedNode?.id || 'none'}
      node={selectedNode}
      onChangeName={(label) => updateSelected((d) => ({ ...d, label }))}
      onChangeType={(type) =>
        updateSelected((d) => ({
          ...d,
          nodeType: type,
          label:
            d.label === NODE_TYPE_META[d.nodeType]?.label
              ? NODE_TYPE_META[type]?.label || d.label
              : d.label,
          config: defaultConfigFor(type),
        }))
      }
      onConfigChange={(patch) =>
        updateSelected((d) => ({ ...d, config: { ...d.config, ...patch } }))
      }
    />
  );

  return (
    <Box sx={{ display: 'flex', flexDirection: 'column', height: '100%', minHeight: 0 }}>
      <AppBar
        position="static"
        color="default"
        elevation={0}
        sx={{ borderBottom: 1, borderColor: 'divider' }}
      >
        <Toolbar sx={{ gap: 1.5, flexWrap: 'wrap', py: 1 }}>
          <Button startIcon={<ArrowBackIcon />} onClick={onCancel} color="inherit">
            返回
          </Button>
          <TextField
            size="small"
            label="流程名称"
            value={name}
            onChange={(e) => setName(e.target.value)}
            sx={{ minWidth: 160 }}
          />
          <TextField
            size="small"
            label="描述（可选）"
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            sx={{ flex: 1, minWidth: 160 }}
          />
          <FormControlLabel
            control={
              <Checkbox
                size="small"
                checked={isDefault}
                onChange={(e) => setIsDefault(e.target.checked)}
              />
            }
            label="默认"
          />
          <Button variant="outlined" onClick={validateNow}>
            校验
          </Button>
          <Button
            variant="contained"
            startIcon={saving ? <CircularProgress size={16} color="inherit" /> : <SaveIcon />}
            onClick={() => void save()}
            disabled={saving}
          >
            保存
          </Button>
        </Toolbar>
      </AppBar>

      {error && (
        <Alert severity="error" onClose={() => setError(null)} sx={{ borderRadius: 0 }}>
          {error}
        </Alert>
      )}
      {success && (
        <Alert severity="success" onClose={() => setSuccess(null)} sx={{ borderRadius: 0 }}>
          {success}
        </Alert>
      )}

      <Box sx={{ flex: 1, minHeight: 0, display: 'flex', position: 'relative' }}>
        <Box
          sx={{
            flex: 1,
            minWidth: 0,
            position: 'relative',
            '& .react-flow__controls': {
              boxShadow: 2,
              borderRadius: 1.5,
              overflow: 'hidden',
              border: 1,
              borderColor: 'divider',
            },
            '& .react-flow__controls-button': {
              bgcolor: 'background.paper',
              color: 'text.primary',
              borderBottom: '1px solid',
              borderColor: 'divider',
              '&:hover': { bgcolor: 'action.hover' },
              '& svg': { fill: 'currentColor' },
            },
            '& .react-flow__attribution': {
              bgcolor: 'transparent',
              color: 'text.secondary',
            },
          }}
        >
          <Paper
            elevation={3}
            sx={{
              position: 'absolute',
              top: 12,
              left: 12,
              zIndex: 10,
              p: 0.75,
              display: 'flex',
              flexWrap: 'wrap',
              gap: 0.75,
              maxWidth: 'calc(100% - 24px)',
            }}
          >
            <Button
              size="small"
              variant="outlined"
              startIcon={<AddIcon />}
              onClick={(e) => setAddAnchor(e.currentTarget)}
            >
              添加节点
            </Button>
            <Menu anchorEl={addAnchor} open={Boolean(addAnchor)} onClose={() => setAddAnchor(null)}>
              {NODE_TYPE_ORDER.map((t) => (
                <MenuItem key={t} onClick={() => addNode(t)}>
                  <Box
                    component="span"
                    sx={{
                      width: 10,
                      height: 10,
                      borderRadius: '50%',
                      bgcolor: NODE_TYPE_META[t].color,
                      mr: 1,
                    }}
                  />
                  {NODE_TYPE_META[t].label}
                </MenuItem>
              ))}
            </Menu>
            <Button
              size="small"
              variant="outlined"
              color="error"
              startIcon={<DeleteOutlineIcon />}
              disabled={!selectedNode}
              onClick={deleteSelected}
            >
              删除
            </Button>
            <Divider orientation="vertical" flexItem />
            <Button
              size="small"
              variant="outlined"
              startIcon={<FitScreenIcon />}
              onClick={() => setNodes((nds) => relayout(nds, edges))}
            >
              自动布局
            </Button>
            <Button
              size="small"
              variant="outlined"
              startIcon={<DownloadIcon />}
              onClick={exportJson}
            >
              导出
            </Button>
            <Button
              size="small"
              variant="outlined"
              startIcon={<UploadIcon />}
              onClick={() => fileInputRef.current?.click()}
            >
              导入
            </Button>
            <input
              ref={fileInputRef}
              type="file"
              accept=".json,application/json"
              hidden
              onChange={importJson}
            />
          </Paper>

          <ReactFlow
            nodes={nodes}
            edges={edges}
            onNodesChange={onNodesChange}
            onEdgesChange={onEdgesChange}
            onConnect={onConnect}
            nodeTypes={nodeTypes}
            fitView
            fitViewOptions={{ padding: 0.25 }}
            minZoom={0.2}
            maxZoom={2}
            onNodeClick={(_, node) => setSelectedId(node.id)}
            onPaneClick={() => setSelectedId(null)}
            onNodesDelete={(deleted) => {
              if (deleted.some((n) => n.id === selectedId)) setSelectedId(null);
            }}
            onBeforeDelete={async ({ nodes: deleting }) =>
              !deleting.some((n) => (n.data as WorkflowFlowNode['data']).nodeType === 'trigger')
            }
            style={{ background: theme.palette.mode === 'dark' ? '#141414' : '#f8fafc' }}
          >
            <Background variant={BackgroundVariant.Dots} gap={18} size={1} />
            <Controls />
            {!isMobile && (
              <MiniMap
                pannable
                zoomable
                nodeColor={(n) =>
                  NODE_TYPE_META[(n.data as WorkflowFlowNode['data']).nodeType]?.color || '#94a3b8'
                }
              />
            )}
          </ReactFlow>
        </Box>

        {!isMobile && (
          <Paper
            square
            elevation={0}
            sx={{
              width: 320,
              borderLeft: 1,
              borderColor: 'divider',
              overflowY: 'auto',
              flexShrink: 0,
            }}
          >
            {configPanel}
          </Paper>
        )}
      </Box>

      {isMobile && (
        <Drawer
          anchor="bottom"
          open={Boolean(selectedNode)}
          onClose={() => setSelectedId(null)}
          slotProps={{ paper: { sx: { maxHeight: '65vh' } } }}
        >
          <Box sx={{ overflowY: 'auto' }}>{configPanel}</Box>
        </Drawer>
      )}
    </Box>
  );
}

export default function WorkflowEditor(props: EditorProps) {
  return (
    <ReactFlowProvider>
      <WorkflowEditorInner {...props} />
    </ReactFlowProvider>
  );
}
