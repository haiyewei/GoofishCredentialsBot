import type { WorkflowDefinition } from '../../types/api';
import { NODE_TYPE_META } from './nodeTypes';

export function validateWorkflow(definition: WorkflowDefinition): string[] {
  const errors: string[] = [];
  const nodes = definition.nodes || [];
  const edges = definition.edges || [];
  const ids = new Set<string>();
  const triggers = nodes.filter((n) => n.type === 'trigger');
  if (nodes.length === 0) errors.push('流程为空：至少需要一个触发节点');
  if (triggers.length === 0) errors.push('缺少触发节点');
  if (triggers.length > 1) errors.push('只能有一个触发节点');
  for (const n of nodes) {
    if (!n.id.trim()) errors.push('节点 id 不能为空');
    if (ids.has(n.id)) errors.push(`节点 id 重复: ${n.id}`);
    ids.add(n.id);
    if (!NODE_TYPE_META[n.type]) errors.push(`未知节点类型: ${n.type} (${n.id})`);
    if (!n.name.trim()) errors.push(`节点名称不能为空: ${n.id}`);
  }
  for (const e of edges) {
    if (!ids.has(e.from)) errors.push(`连线起点不存在: ${e.from}`);
    if (!ids.has(e.to)) errors.push(`连线终点不存在: ${e.to}`);
    if (nodes.some((n) => n.id === e.to && n.type === 'trigger')) {
      errors.push(`触发节点不能作为连线目标: ${e.to}`);
    }
  }
  return errors;
}
