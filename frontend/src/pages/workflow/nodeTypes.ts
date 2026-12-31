export interface NodeTypeMeta {
  label: string;
  color: string;
  desc: string;
  inputs: number;
  outputs: { key: string; label: string }[];
}

export const NODE_TYPE_META: Record<string, NodeTypeMeta> = {
  trigger: {
    label: '触发',
    color: '#22c55e',
    desc: '订单支付成功 / 待发货时触发（流程入口）',
    inputs: 0,
    outputs: [{ key: 'output_1', label: '下一步' }],
  },
  condition: {
    label: '条件判断',
    color: '#ec4899',
    desc: '按受限表达式分支：output_1=成立，output_2=不成立',
    inputs: 1,
    outputs: [
      { key: 'output_1', label: '成立' },
      { key: 'output_2', label: '不成立' },
    ],
  },
  delivery: {
    label: '发货',
    color: '#f59e0b',
    desc: '执行自动发货规则并将内容发给买家',
    inputs: 1,
    outputs: [{ key: 'output_1', label: '下一步' }],
  },
  ship: {
    label: '标记发货',
    color: '#8b5cf6',
    desc: '调用平台 API 标记发货（虚拟发货 / 免拼发货）',
    inputs: 1,
    outputs: [{ key: 'output_1', label: '下一步' }],
  },
  delay: {
    label: '延迟',
    color: '#6b7280',
    desc: '固定或随机延迟后继续',
    inputs: 1,
    outputs: [{ key: 'output_1', label: '下一步' }],
  },
  autoreply: {
    label: '等待回复',
    color: '#3b82f6',
    desc: '发送提示消息并等待买家回复关键词后继续',
    inputs: 1,
    outputs: [{ key: 'output_1', label: '收到回复后' }],
  },
  notify: {
    label: '通知',
    color: '#06b6d4',
    desc: '发送通知消息给买家',
    inputs: 1,
    outputs: [{ key: 'output_1', label: '下一步' }],
  },
};

export const NODE_TYPE_ORDER = ['delivery', 'ship', 'delay', 'autoreply', 'notify', 'condition'];

export const SHIP_MODES = [
  { value: 'virtual', label: '虚拟发货', desc: '确认发货，适用于虚拟商品/无需物流' },
  { value: 'freeshipping', label: '免拼发货', desc: '免拼发货，适用于拼单商品直接发货' },
];

export const DELAY_MODES = [
  { value: 'fixed', label: '固定时间' },
  { value: 'random', label: '浮动时间（随机区间）' },
];

export const MATCH_MODES = [
  { value: 'contains', label: '包含关键词' },
  { value: 'exact', label: '精确匹配' },
];

export const CONDITION_TEMPLATES = [
  { label: '商品价格', expr: 'order.price > 100' },
  { label: '商品数量', expr: 'order.quantity > 1' },
  { label: '商品名称包含', expr: 'order.goodsName.includes("")' },
  { label: '商品ID', expr: 'order.goodsId == ""' },
  { label: '买家昵称', expr: 'order.buyerNick == ""' },
  { label: '订单状态', expr: 'order.status == "pending_shipment"' },
];

export type NodeConfig = Record<string, unknown>;

export function defaultConfigFor(type: string): NodeConfig {
  switch (type) {
    case 'ship':
      return { deliveryMode: 'virtual' };
    case 'condition':
      return { expression: '' };
    case 'delay':
      return { delayMode: 'fixed', delayMs: 1000, delayMinMs: 0, delayMaxMs: 10000 };
    case 'autoreply':
      return { promptMessage: '', keywords: ['确认', '同意', '好的'], matchMode: 'contains' };
    case 'notify':
      return { message: '' };
    default:
      return {};
  }
}
