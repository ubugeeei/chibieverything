let activeEffect: (() => void) | null = null;

type Dep = Set<() => void>;
const targetMap = new WeakMap<object, Map<string | symbol, Dep>>();

function track(target: object, key: string | symbol): void {
  if (!activeEffect) return;
  let depsMap = targetMap.get(target);
  if (!depsMap) {
    depsMap = new Map();
    targetMap.set(target, depsMap);
  }
  let dep = depsMap.get(key);
  if (!dep) {
    dep = new Set();
    depsMap.set(key, dep);
  }
  dep.add(activeEffect);
}

function trigger(target: object, key: string | symbol): void {
  const depsMap = targetMap.get(target);
  if (!depsMap) return;
  const dep = depsMap.get(key);
  if (!dep) return;
  dep.forEach((effect) => effect());
}

export function reactive<T extends object>(target: T): T {
  return new Proxy(target, {
    get(target, key, receiver) {
      const result = Reflect.get(target, key, receiver);
      track(target, key);
      return result;
    },
    set(target, key, value, receiver) {
      const result = Reflect.set(target, key, value, receiver);
      trigger(target, key);
      return result;
    },
  });
}

export interface Ref<T> {
  value: T;
}

export function ref<T>(value: T): Ref<T> {
  const r = reactive({ value });
  return r;
}

export function effect(fn: () => void): void {
  const run = () => {
    activeEffect = run;
    fn();
    activeEffect = null;
  };
  run();
}
