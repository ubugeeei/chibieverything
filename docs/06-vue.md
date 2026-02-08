# 第 6 章: Vue 風フレームワーク -- chibivue

## 概要

この章では、Vue.js にインスパイアされた UI フレームワークを TypeScript で実装します。リアクティビティシステム、仮想 DOM、コンポーネントシステムの 3 つの柱を自作し、それらを組み合わせて「状態が変わると画面が自動的に更新される」仕組みを構築します。

学ぶこと:

- `Proxy` を使ったリアクティビティシステム（依存追跡と自動通知）
- 仮想 DOM（VNode）によるUIの宣言的記述
- `h` 関数による仮想 DOM ノードの生成
- 仮想 DOM から実 DOM へのマウント処理
- `createApp` によるコンポーネントの初期化とリアクティブな再レンダリング

完成すると、以下のようなカウンターアプリが動作します。

```js
const App = {
  setup() {
    const count = ref(0);
    return () =>
      h("div", null,
        h("p", null, `Count: ${count.value}`),
        h("button", { onClick: () => count.value++ }, "Increment"),
      );
  },
};

createApp(App).mount("#app");
```

ボタンをクリックするたびにカウントが自動的に更新されます。

## 背景知識

### なぜフレームワークが必要なのか

素の DOM API でUIを構築すると、「状態が変わったらどの DOM 要素を更新するか」を手動で管理する必要があります。アプリケーションが大きくなると、この手動同期は複雑でバグの温床になります。

Vue のようなリアクティブフレームワークは、この問題を以下のように解決します。

```
状態（data）──[自動追跡]──> 依存関係
    │                        │
    │ 変更                   │ 通知
    v                        v
  Proxy の set トラップ   effect の再実行
                             │
                             v
                       render 関数の呼び出し
                             │
                             v
                       仮想 DOM の生成
                             │
                             v
                       実 DOM の更新
```

### 3 つの柱

**1. リアクティビティシステム**

オブジェクトのプロパティへのアクセス（get）と変更（set）を自動的に検知する仕組みです。ES2015 の `Proxy` を使って実装します。

**2. 仮想 DOM**

実 DOM を直接操作する代わりに、軽量な JavaScript オブジェクト（VNode）でUIの構造を表現します。状態が変わるたびに新しい VNode ツリーを生成し、それを実 DOM に反映します。

**3. コンポーネント**

`setup` 関数でリアクティブな状態を作り、レンダリング関数を返す。`createApp` がこれらを束ねて、初期マウントとリアクティブな再レンダリングを管理します。

### Vue 3 との対応

chibivue は Vue 3 の Composition API を大幅に簡略化したものです。

| Vue 3 の概念 | chibivue の対応 |
|---|---|
| `reactive()` | `reactive()` -- Proxy による追跡 |
| `ref()` | `ref()` -- `reactive({ value })` のラッパー |
| `watchEffect()` | `effect()` -- 依存追跡 + 自動再実行 |
| `h()` | `h()` -- VNode の生成 |
| `createApp()` | `createApp()` -- アプリの初期化 |
| テンプレートコンパイル | 未実装（`h` 関数を直接使用） |
| patch / diff | 未実装（毎回フルレンダリング） |

## ステップバイステップの実装ガイド

### プロジェクト構成

```
packages/chibivue/
├── package.json
├── tsdown.config.ts
└── src/
    ├── index.ts        # 公開 API のエクスポート
    ├── reactivity.ts   # リアクティビティシステム
    ├── vnode.ts        # 仮想 DOM
    ├── renderer.ts     # DOM レンダラ
    └── component.ts    # コンポーネントシステム
```

### Step 1: リアクティビティシステムを実装する

リアクティビティシステムは chibivue の心臓部です。3 つの関数（`track`, `trigger`, `reactive`）と 1 つのグローバル変数（`activeEffect`）で構成されます。

```typescript
// packages/chibivue/src/reactivity.ts

let activeEffect: (() => void) | null = null;
```

`activeEffect` は「現在実行中の副作用関数」を保持するグローバル変数です。プロパティの読み取り時に「誰がこのプロパティに依存しているか」を記録するために使います。

**依存関係の追跡（track）**

```typescript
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
```

`targetMap` の構造は以下の通りです。

```
WeakMap {
  target(object) => Map {
    key(string) => Set { effect1, effect2, ... }
  }
}
```

`WeakMap` を使う理由は、ターゲットオブジェクトがガベージコレクションされたときに依存関係も自動的に解放されるようにするためです。

**変更の通知（trigger）**

```typescript
function trigger(target: object, key: string | symbol): void {
  const depsMap = targetMap.get(target);
  if (!depsMap) return;
  const dep = depsMap.get(key);
  if (!dep) return;
  dep.forEach((effect) => effect());
}
```

プロパティが変更されたら、そのプロパティに依存している全ての effect 関数を再実行します。

**reactive 関数**

```typescript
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
```

`Proxy` は ES2015 で導入されたメタプログラミング機構で、オブジェクトへのあらゆる操作を横取り（トラップ）できます。

- **get トラップ**: プロパティが読まれたとき `track` を呼んで依存関係を記録
- **set トラップ**: プロパティが書き換えられたとき `trigger` を呼んで依存者に通知

**ref 関数**

```typescript
export interface Ref<T> {
  value: T;
}

export function ref<T>(value: T): Ref<T> {
  const r = reactive({ value });
  return r;
}
```

`ref` はプリミティブ値（数値、文字列など）をリアクティブにするラッパーです。`reactive` は `Proxy` を使うためオブジェクトにしか適用できないので、`{ value: T }` というオブジェクトで包みます。`.value` でアクセスすることで Proxy の get/set トラップが発火します。

**effect 関数**

```typescript
export function effect(fn: () => void): void {
  const run = () => {
    activeEffect = run;
    fn();
    activeEffect = null;
  };
  run();
}
```

`effect` の動作:

1. `activeEffect` に自分自身（`run`）をセット
2. 渡された関数 `fn` を実行
3. `fn` 内でリアクティブオブジェクトのプロパティが読まれると `track` が呼ばれ、`run` が依存として登録される
4. `activeEffect` をクリア
5. 後でそのプロパティが変更されると `trigger` → `run` が再実行 → UIが更新

### Step 2: 仮想 DOM を定義する

```typescript
// packages/chibivue/src/vnode.ts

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
```

`h` 関数（hyperscript の略）は VNode を生成するファクトリ関数です。

使用例:

```typescript
// <div><p>Hello</p><p>World</p></div> に相当
h("div", null,
  h("p", null, "Hello"),
  h("p", null, "World"),
)
```

生成される VNode オブジェクト:

```js
{
  tag: "div",
  props: null,
  children: [
    { tag: "p", props: null, children: ["Hello"] },
    { tag: "p", props: null, children: ["World"] },
  ]
}
```

### Step 3: レンダラを実装する

VNode ツリーを実際の DOM に変換（マウント）するレンダラです。

```typescript
// packages/chibivue/src/renderer.ts

import type { VNode } from "./vnode";

export function render(vnode: VNode | string, container: HTMLElement): void {
  container.innerHTML = "";
  mount(vnode, container);
}
```

`render` は毎回 `innerHTML` をクリアしてからマウントし直します。これは差分アルゴリズムなしの最もシンプルな実装です。

```typescript
function mount(vnode: VNode | string, container: HTMLElement): void {
  if (typeof vnode === "string") {
    container.appendChild(document.createTextNode(vnode));
    return;
  }

  const el = document.createElement(vnode.tag);

  if (vnode.props) {
    for (const [key, value] of Object.entries(vnode.props)) {
      if (key.startsWith("on") && typeof value === "function") {
        const event = key.slice(2).toLowerCase();
        el.addEventListener(event, value as EventListener);
      } else {
        el.setAttribute(key, String(value));
      }
    }
  }

  for (const child of vnode.children) {
    mount(child, el);
  }

  container.appendChild(el);
}
```

`mount` の処理:

1. **文字列の場合**: テキストノードを作成
2. **VNode の場合**:
   a. `createElement` で DOM 要素を生成
   b. `props` を処理:
      - `on` で始まるキー（例: `onClick`）はイベントリスナーとして登録
      - それ以外は HTML 属性として設定
   c. `children` を再帰的にマウント
   d. 親要素に追加

### Step 4: コンポーネントシステムを実装する

```typescript
// packages/chibivue/src/component.ts

import type { VNode } from "./vnode";
import { effect } from "./reactivity";
import { render } from "./renderer";

export interface ComponentOptions {
  setup: () => () => VNode;
}

export function createApp(component: ComponentOptions) {
  return {
    mount(selector: string) {
      const container = document.querySelector(selector);
      if (!container) {
        throw new Error(`Cannot find element: ${selector}`);
      }

      const renderFn = component.setup();

      effect(() => {
        const vnode = renderFn();
        render(vnode, container as HTMLElement);
      });
    },
  };
}
```

`createApp` の動作:

1. `component.setup()` を呼んでレンダリング関数を取得
2. `effect` にレンダリング処理をラップして渡す
3. 初回実行時: `renderFn()` が呼ばれ、VNode が生成され、実 DOM にマウントされる。この間に `ref` の `.value` が読まれると、track によりこの effect が依存として登録される
4. 状態変更時: `ref` の `.value` が変更されると trigger が発火し、effect が再実行される。新しい VNode が生成され、実 DOM が更新される

全体の流れを図示すると以下のようになります。

```
createApp(App).mount("#app")
    │
    v
App.setup() ──> renderFn（クロージャ、count を参照）
    │
    v
effect(() => {
  const vnode = renderFn();  ──> count.value を読む ──> track: effect が count に依存
  render(vnode, container);  ──> 実 DOM を生成
})
    │
    │  ユーザがボタンをクリック
    v
count.value++ ──> trigger ──> effect を再実行
    │
    v
renderFn() ──> 新しい VNode（Count: 1）
    │
    v
render(vnode, container) ──> DOM を更新
```

### Step 5: 公開 API をエクスポートする

```typescript
// packages/chibivue/src/index.ts

export { reactive, ref, effect } from "./reactivity";
export type { Ref } from "./reactivity";
export { h } from "./vnode";
export type { VNode } from "./vnode";
export { render } from "./renderer";
export { createApp } from "./component";
export type { ComponentOptions } from "./component";
```

## 動作確認方法

### ビルド

```bash
cd packages/chibivue
pnpm install
pnpm build
```

ビルドが成功すると `dist/` ディレクトリに以下のファイルが生成されます。

- `dist/index.js` -- ESM 形式
- `dist/index.cjs` -- CommonJS 形式
- `dist/index.d.ts` -- TypeScript 型定義

### サンプルアプリの実行

`examples/chibivue-app/index.html` に動作サンプルが用意されています。

```html
<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <title>chibivue app</title>
  </head>
  <body>
    <div id="app"></div>
    <script type="module">
      import { createApp, ref, h } from "chibivue";

      const App = {
        setup() {
          const count = ref(0);
          return () =>
            h(
              "div",
              null,
              h("p", null, `Count: ${count.value}`),
              h("button", { onClick: () => count.value++ }, "Increment"),
            );
        },
      };

      createApp(App).mount("#app");
    </script>
  </body>
</html>
```

開発サーバで確認する場合:

```bash
# ワークスペースルートから
pnpm --filter chibivue dev  # chibivue のウォッチビルド

# 別のターミナルで examples/chibivue-app を vite や live-server などで配信
```

ブラウザで開くと「Count: 0」と「Increment」ボタンが表示され、ボタンをクリックするたびにカウントが増えます。

### 動作の確認ポイント

1. 初期表示で「Count: 0」が表示されること
2. 「Increment」ボタンをクリックすると「Count: 1」「Count: 2」... と増えること
3. ボタンクリックのたびに DOM が更新されること（開発者ツールの Elements タブで確認）

## 次のステップ

ここまでで基本的なリアクティブ UI フレームワークが動くようになりました。以下の課題に挑戦して拡張してみてください。

1. **差分アルゴリズム（patch / diff）**: 現在は毎回 `innerHTML` をクリアしていますが、旧 VNode と新 VNode を比較して変更のあった部分だけを更新するようにする。これにより、フォーカス状態やスクロール位置が保持される
2. **computed**: `computed(() => count.value * 2)` のような算出プロパティを実装する。依存が変更されるまでキャッシュを保持する
3. **watch**: `watch(source, callback)` で特定のリアクティブ値の変更を監視する
4. **テンプレートコンパイラ**: `<template>` 文字列を `h` 関数呼び出しに変換するコンパイラを実装する
5. **ライフサイクルフック**: `onMounted`, `onUnmounted` を実装して、コンポーネントのライフサイクルを管理する
6. **props と emit**: 親子コンポーネント間のデータ受け渡しを実装する
7. **第 5 章との統合**: chibrowser にフレームワークの概念を組み込み、ブラウザ上で chibivue アプリが動く完全なスタックを実現する

---

前の章: [第 5 章: ブラウザエンジン -- chibrowser](./05-browser.md)
