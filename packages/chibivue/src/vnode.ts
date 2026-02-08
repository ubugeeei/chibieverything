export interface VNode {
  tag: string;
  props: Record<string, unknown> | null;
  children: (VNode | string)[];
}

export function h(
  tag: string,
  props: Record<string, unknown> | null,
  ...children: (VNode | string)[]
): VNode {
  return { tag, props, children };
}
