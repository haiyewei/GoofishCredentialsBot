import { type Edge, MarkerType, type Node } from '@xyflow/react';
import type { WorkflowDefinition, WorkflowEdgeDef, WorkflowNodeDef } from '../../types/api';
import { defaultConfigFor, NODE_TYPE_META } from './nodeTypes';

export interface WorkflowNodeData extends Record<string, unknown> {
  label: string;
  nodeType: string;
  config: Record<string, unknown>;
}

export type WorkflowFlowNode = Node<WorkflowNodeData, 'workflow'>;

const EDGE_STYLE = { stroke: '#64748b', strokeWidth: 2 };
const EDGE_MARKER = { type: MarkerType.ArrowClosed, color: '#64748b' };

export function createDefaultDefinition(): WorkflowDefinition {
  return {
    schemaVersion: 1,
    nodes: [
      { id: 'trigger', type: 'trigger', name: '触发', config: {}, x: 80, y: 200 },
      { id: 'delivery_1', type: 'delivery', name: '发货', config: {}, x: 360, y: 200 },
      {
        id: 'ship_1',
        type: 'ship',
        name: '标记发货',
        config: { deliveryMode: 'virtual' },
        x: 640,
        y: 200,
      },
    ],
    edges: [
      { id: 'e1', from: 'trigger', fromPort: 'output_1', to: 'delivery_1', toPort: 'input_1' },
      { id: 'e2', from: 'delivery_1', fromPort: 'output_1', to: 'ship_1', toPort: 'input_1' },
    ],
  };
}

export function definitionToFlow(definition: WorkflowDefinition | undefined): {
  nodes: WorkflowFlowNode[];
  edges: Edge[];
} {
  const def = definition?.nodes?.length ? definition : createDefaultDefinition();
  const nodes: WorkflowFlowNode[] = def.nodes.map((n) => ({
    id: n.id,
    type: 'workflow',
    position: {
      x: n.x || 80 + (def.nodes.indexOf(n) % 3) * 280,
      y: n.y || 160 + Math.floor(def.nodes.indexOf(n) / 3) * 150,
    },
    width: 200,
    data: {
      label: n.name,
      nodeType: n.type,
      config: { ...(n.config || {}) },
    },
  }));
  const edges: Edge[] = (def.edges || []).map((e, i) => ({
    id: e.id || `e_${i}_${e.from}_${e.to}`,
    source: e.from,
    sourceHandle: e.fromPort || 'output_1',
    target: e.to,
    targetHandle: e.toPort || 'input_1',
    type: 'smoothstep',
    style: EDGE_STYLE,
    markerEnd: EDGE_MARKER,
  }));
  return { nodes, edges };
}

export function flowToDefinition(nodes: WorkflowFlowNode[], edges: Edge[]): WorkflowDefinition {
  const defNodes: WorkflowNodeDef[] = nodes.map((n) => ({
    id: n.id,
    type: n.data.nodeType,
    name: n.data.label || NODE_TYPE_META[n.data.nodeType]?.label || n.id,
    config: { ...n.data.config },
    x: Math.round(n.position.x),
    y: Math.round(n.position.y),
  }));
  const nodeIds = new Set(nodes.map((n) => n.id));
  const defEdges: WorkflowEdgeDef[] = edges
    .filter((e) => nodeIds.has(e.source) && nodeIds.has(e.target))
    .map((e) => ({
      id:
        e.id.startsWith('e_') && e.id.length > 12
          ? e.id
          : `e_${e.source}_${e.target}_${Math.random().toString(36).slice(2, 8)}`,
      from: e.source,
      fromPort: (e.sourceHandle as string) || 'output_1',
      to: e.target,
      toPort: (e.targetHandle as string) || 'input_1',
    }));
  return { schemaVersion: 1, nodes: defNodes, edges: defEdges };
}

export function createFlowNode(type: string, position: { x: number; y: number }): WorkflowFlowNode {
  const meta = NODE_TYPE_META[type] || NODE_TYPE_META.delivery;
  return {
    id: `${type}_${Date.now()}_${Math.floor(Math.random() * 1000)}`,
    type: 'workflow',
    position,
    width: 200,
    data: { label: meta.label, nodeType: type, config: defaultConfigFor(type) },
  };
}

/** 简单 BFS 自动布局 */
export function relayout(nodes: WorkflowFlowNode[], edges: Edge[]): WorkflowFlowNode[] {
  const def = flowToDefinition(nodes, edges);
  const outgoing = new Map<string, string[]>();
  const incoming = new Map<string, number>();
  def.nodes.forEach((n) => {
    outgoing.set(n.id, []);
    incoming.set(n.id, 0);
  });
  def.edges.forEach((e) => {
    outgoing.get(e.from)?.push(e.to);
    incoming.set(e.to, (incoming.get(e.to) || 0) + 1);
  });
  const depth = new Map<string, number>();
  const queue: { id: string; d: number }[] = [];
  def.nodes
    .filter((n) => n.type === 'trigger' || (incoming.get(n.id) || 0) === 0)
    .forEach((n) => {
      depth.set(n.id, 0);
      queue.push({ id: n.id, d: 0 });
    });
  while (queue.length) {
    const { id, d } = queue.shift()!;
    for (const next of outgoing.get(id) || []) {
      if (!depth.has(next)) {
        depth.set(next, d + 1);
        queue.push({ id: next, d: d + 1 });
      }
    }
  }
  const groups = new Map<number, string[]>();
  def.nodes.forEach((n, idx) => {
    const d = depth.has(n.id)
      ? (depth.get(n.id) as number)
      : Math.max(0, ...Array.from(depth.values())) + 1 + idx;
    if (!groups.has(d)) groups.set(d, []);
    groups.get(d)!.push(n.id);
  });
  const positions = new Map<string, { x: number; y: number }>();
  groups.forEach((ids, d) => {
    const total = (ids.length - 1) * 130;
    ids.forEach((id, i) => {
      positions.set(id, { x: 80 + d * 280, y: 240 + i * 130 - total / 2 });
    });
  });
  return nodes.map((n) => ({
    ...n,
    position: positions.get(n.id) || n.position,
  }));
}
