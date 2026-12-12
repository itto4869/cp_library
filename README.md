# cp_library

競技プログラミング用の Rust ライブラリです。よく使うアルゴリズム、データ構造、数値計算、グリッド補助関数、出力補助をまとめています。

## ライセンス

[CC0 1.0 Universal](LICENSE) を適用しています。

## 環境

- Rust edition: 2024
- Rust version: 1.89.0
- 外部依存: `cp_data_structure` のみ `ac-library-rs = "0.2.0"`（セグメント木・遅延セグメント木用 MapMonoid）

## 使い方

ジャンルごとに独立したクレートを持つ Cargo workspace です。提出用コードへまとめる際に依存ジャンルを選べるよう、使うクレートだけを追加してください。ルートは workspace 管理専用で、`cp_library` という単一クレートは提供しません。

別プロジェクトからローカル依存として使う場合（グラフと整数アルゴリズムの例）:

```toml
[dependencies]
cp_graph = { path = "../cp_library/crates/graph" }
cp_algorithm = { path = "../cp_library/crates/algorithm" }
```

```rust
use cp_graph::topological_sort;
use cp_algorithm::inversion_count;

assert_eq!(topological_sort(&[vec![1], vec![]]), Some(vec![0, 1]));
assert_eq!(inversion_count(&[3, 1, 2]), 2);
```

従来の `cp_library::graph::...` は `cp_graph::...`、`cp_library::data_structure::...` は `cp_data_structure::...` のように置き換えます。`cp_library::lis` は `cp_algorithm::lis`、出力マクロは `cp_utils::yes_no!` / `cp_utils::yes_no_custom!` です。

クレート間の依存はありません。`ac-library-rs` に依存するのは `cp_data_structure` だけです。分割単位はジャンルであり、同じジャンル内の未使用コードの除去は利用する提出用結合ツールの仕様に依存します。

全クレートのテスト:

```sh
cargo test --workspace
```

特定のクレートだけをテストする場合:

```sh
cargo test -p cp_graph
```

## クレート一覧

| クレート | パス | 内容 |
| --- | --- | --- |
| `cp_algorithm` | `crates/algorithm` | LIS、転倒数、偏角ソート |
| `cp_data_structure` | `crates/data_structure` | 累積和、01配列の区間転倒数、遅延セグメント木用 MapMonoid、IntervalSet、Trie 系、treap、RBST、重み付き Union-Find |
| `cp_graph` | `crates/graph` | ダイクストラ法、トポロジカルソート、Functional Graph、根付き木の親・走査順序 |
| `cp_grid` | `crates/grid` | 4 近傍・8 近傍 |
| `cp_math` | `crates/math` | 基数変換、組み合わせ、gcd/lcm、素数判定、素数列挙、素因数分解 |
| `cp_utils` | `crates/utils` | Yes/No 出力補助 |

各クレートの `src/lib.rs` から従来のジャンル内の API を公開します。バージョン・edition・最低 Rust バージョン・ライセンスはルートの `[workspace.package]` で共通管理しています。

以下の計算量では、特に記載がない限り、要素の比較・演算・型変換・複製を定数時間、要素 1 個を定数空間として数えます。入力の参照先を除き、戻り値と構築したデータ構造は空間に含めます。

## Algorithm

### polar_angle_sort

整数座標の点 `(x, y)` を、正の x 軸から反時計回りの偏角順 `[0, 2π)` に並べた `Vec` を返します。

```rust
use cp_algorithm::polar_angle_sort;

let points = vec![(0, -1), (-1, 0), (0, 1), (1, 0)];
assert_eq!(polar_angle_sort(&points), vec![(1, 0), (0, 1), (-1, 0), (0, -1)]);
```

- 引数は `&[(T, T)]`（`T: Clone + TryInto<i128>`）。入力を変更・消費しません。空入力も扱えます。
- 原点 `(0, 0)` は先頭に置きます。同じ方向の点は距離によらず入力順を保ち、重複も残します。
- 浮動小数点を使わず、半平面と外積の積の項を比較します。`i64` 全域に対応し、`i32`・`usize`・`i128` なども使えます。
- 座標の `i128` への変換、または比較時の積が `i128` に収まらない場合は panic します。
- 時間 `O(n log n)`、結果を含む追加空間 `O(n)`。

### inversion_count

`i < j` かつ `a[i] > a[j]` を満たす組の数を `usize` で返します。同じ値同士は数えません。負数・重複・各整数型の最大値と最小値を扱えます。

```rust
use cp_algorithm::inversion_count;

assert_eq!(inversion_count(&[3, -1, 2, -1]), 4);
```

- 引数: `&[T]`（`T: Ord`）。元の配列を変更せず、値の clone も不要です。
- 空配列の転倒数は 0 です。転倒数が `usize::MAX` を超える場合は panic します。
- 座標圧縮と Fenwick Tree により時間 `O(n log n)`、追加空間 `O(n)`（比較を定数時間とする）。

### LIS

`lis` は狭義単調増加部分列の最大長を返します。

```rust
use cp_algorithm::lis;

let a = vec![1, 3, 5, 2, 4, 6];
assert_eq!(lis(&a), 4);
```

- パス: `cp_algorithm::lis`
- 要素数を `n`、LIS の長さを `k` とすると、時間は `O(n log(k + 1))`、追加空間は `O(k)` です。空入力では 0 を返します。

## Data Structure

### prefix_sum

`&[T]` を受け取り、先頭に 0 を置いた累積和を通常の `Vec<T>` で返します。

```rust
use cp_data_structure::prefix_sum::prefix_sum;

let values = vec![2i64, -1, 4, 3];
let sums = prefix_sum(&values);
assert_eq!(sums, vec![0, 2, 1, 5, 8]);
assert_eq!(sums[3] - sums[1], 3); // 半開区間 [1, 3) の和
```

- `prefix_sum(values: &[T]) -> Vec<T>`: 入力を借用し、消費・変更しません。`Vec`・配列・部分スライスを参照で渡せます。入力の長さが `n` の場合、戻り値の長さは `n + 1` です。
- `sums[i]` は先頭 `i` 要素の和。空配列に対しては `[0]` を返します。
- `[l, r)` の和は `sums[r] - sums[l]` で取得します（`0 <= l <= r <= n`）。
- `T: Clone + Default + Add<Output = T>` で、`Default` が 0 を表す型を使います。`usize`・`i64`・`i128`・ACL の modint などに対応します。
- 整数では累積和・区間和が型の範囲内に収まるようにしてください。浮動小数点数では丸め誤差が生じます。
- 前計算は時間・空間 `O(n)`、累積和の差による区間和取得は `O(1)`（数値演算を定数時間とする）。

### BinaryInversion

01配列の1点代入と、任意の半開区間 `[l, r)` 内の転倒数取得に対応します。区間内で 1 が 0 より前にある組の数を `usize` で返します。

```rust
use cp_data_structure::binary_inversion::BinaryInversion;

let mut tree = BinaryInversion::new(&[1, 0, 1, 0]);
assert_eq!(tree.query(0, 4), 3);
assert_eq!(tree.query(1, 4), 1);
tree.set(1, 1);
assert_eq!(tree.query(0, 3), 0);
assert_eq!(tree.all_inversions(), 3);
```

| API | 説明 |
| --- | --- |
| `new<T: Clone + TryInto<u8>>(values: &[T])` | 0 と 1 の配列から構築。空配列も可 |
| `set(index, value)` | 指定位置を 0 または 1 に代入 |
| `query(l, r)` | `[l, r)` 内の転倒数。空区間は 0 |
| `all_inversions()` | 配列全体の転倒数 |
| `len()` / `is_empty()` | 配列長 / 空判定 |

入力は `u8` 固定ではなく、`usize`・`i64` などの整数型を使用できます。`set` も `T: TryInto<u8>` の値を受け取ります。空配列は `BinaryInversion::new::<usize>(&[])` のように型を指定してください。構築・更新時に転倒数が `usize::MAX` を超える場合は panic します。更新中に桁あふれした場合、その構造体は以後使用しないでください。

0・1 以外の値、範囲外の添字、`l <= r <= len()` を満たさない区間は panic します。内部では各区間の 0 の個数・1 の個数・転倒数を保持するセグメント木を使い、左右の結合時に「左の 1 の個数 × 右の 0 の個数」を加算します。構築は時間・空間 `O(n)`、更新・区間取得は `O(log n)`、全体の転倒数・配列長・空判定は `O(1)` です。構築後の各操作の追加空間は `O(1)` です。

### 遅延セグメント木用 MapMonoid

`cp_data_structure::lazy_segtree_map_monoid` は [ac-library-rs の MapMonoid](https://docs.rs/ac-library-rs/0.2.0/ac_library/lazysegtree/trait.MapMonoid.html) を実装する型を提供します。利用側でも `ac-library-rs = "0.2.0"` を依存に追加してください。

| 型 | 更新 / 取得 | 作用 `F` | 集約値 `S` |
| --- | --- | --- | --- |
| `RangeAddSum<T = i64>` | 区間加算 / 和 | `T` | `SumLen<T>` |
| `RangeAssignSum<T = i64>` | 区間代入 / 和 | `Option<T>` | `SumLen<T>` |
| `RangeAffineSum<T = i64>` | `x → a*x+b` / 和 | `(T, T)` | `SumLen<T>` |
| `RangeAddMin<T = i64>` | 区間加算 / 最小値 | `T` | `Option<T>` |
| `RangeAddMax<T = i64>` | 区間加算 / 最大値 | `T` | `Option<T>` |
| `RangeAssignMin<T = i64>` | 区間代入 / 最小値 | `Option<T>` | `Option<T>` |
| `RangeAssignMax<T = i64>` | 区間代入 / 最大値 | `Option<T>` | `Option<T>` |

```rust
use ac_library::{LazySegtree, ModInt998244353 as Mint};
use cp_data_structure::lazy_segtree_map_monoid::{
    RangeAddSum, RangeAssignMin, RangeAffineSum, SumLen,
};

let leaves = vec![1, 2, 3].into_iter().map(SumLen::new).collect::<Vec<_>>();
let mut sums = LazySegtree::<RangeAddSum>::from(leaves);
sums.apply_range(0..2, 10);
assert_eq!(sums.prod(0..3).sum, 26);

let mut mins = LazySegtree::<RangeAssignMin>::from(vec![Some(3), Some(7)]);
mins.apply_range(.., Some(0));
assert_eq!(mins.all_prod(), Some(0));

let mut unsigned_mins = LazySegtree::<RangeAssignMin<usize>>::from(vec![Some(3), Some(7)]);
unsigned_mins.apply_range(.., Some(2));
assert_eq!(unsigned_mins.all_prod(), Some(2));

let mut affine = LazySegtree::<RangeAffineSum<Mint>>::from(
    vec![SumLen::new(Mint::new(2)); 3],
);
affine.apply_range(.., (Mint::new(3), Mint::new(1)));
assert_eq!(affine.all_prod().sum.val(), 21);
```

- `SumLen::new(value)` は和が `value`、長さが 1 の葉を作ります。集約結果は公開フィールド `sum` / `len` から取得できます。空区間の単位元は和 0・長さ 0 です。
- 最小値・最大値も型引数 `T`（既定値 `i64`）を指定でき、`i128`・`usize` などが使えます。代入は `T: Clone + Ord`、加算はさらに `Default + Add<Output = T>` が必要です。加算では `T::default()` が 0 で、加算が大小関係を保つ必要があります。整数の桁あふれを起こさない範囲で使ってください。
- 最小値・最大値の葉は `Some(value)`、空区間は `None` です。空区間に作用しても `None` を保ちます。
- 代入作用の `None` は何もしない操作です。0 を代入するときは `Some(0)` を使います。
- **`LazySegtree::new(n)` は空区間の単位元で初期化されます。** 値 0 の配列を作る場合も `vec![SumLen::new(0); n]` や `vec![Some(0); n]` から構築してください。
- `composition(f, g)` は `g` の後に `f` を適用します。アフィン作用では `(a_f*a_g, a_f*b_g+b_f)` です。
- 和の型 `T` は `Clone + Default + TryFrom<usize> + Add<Output = T> + Mul<Output = T>` を満たす半環を想定します。`Default` は 0、`usize` から変換した 1 は乗法単位元を表す必要があります。`usize`・`u32`・`i32`・`i64`・`i128`・ACL の modint などに対応します。整数の和・積・作用の合成は中間値も型の範囲内で使用してください。要素数の `usize` から `T` への変換に失敗すると panic します（modint は法で剰余を取ります）。
- 葉の生成と各 Monoid・MapMonoid 演算は時間・追加空間ともに `O(1)` です。ACL の遅延セグメント木は構築時間・保持空間が `O(n)`、区間更新・区間取得が `O(log(n + 1))` 時間、全体の取得が `O(1)` 時間です。

### IntervalSet

`intervalset` モジュールの `IntervalSet<T = i64>` は、`T: Clone + Ord` を端点とする半開区間 `[l, r)` の集合を `BTreeMap` で管理します。`IntervalSet::<usize>::new()` や `IntervalSet::<i128>::new()` のように型を指定できます。重なる区間や隣接する区間は自動で結合します。

```rust
use cp_data_structure::intervalset::IntervalSet;

let mut set = IntervalSet::new();
set.insert(1, 4);
set.insert(4, 8);
assert_eq!(set.iter().collect::<Vec<_>>(), vec![(1, 8)]);
set.remove(3, 6);
assert_eq!(set.iter().collect::<Vec<_>>(), vec![(1, 3), (6, 8)]);
assert!(set.contains(2));
assert!(!set.contains(3));
```

| API | 説明 |
| --- | --- |
| `new()` / `default()` | 空の区間集合を作成 |
| `insert(l, r)` | `[l, r)` を追加し、重複・隣接区間を結合 |
| `remove(l, r)` | `[l, r)` を削除し、必要なら区間を分割 |
| `contains(point)` | 点がいずれかの区間に含まれるか判定 |
| `contains_range(l, r)` | `[l, r)` 全体が覆われているか判定。空区間は `true` |
| `interval_containing(point)` | 点を含む区間を `Option<(T, T)>` で返す |
| `iter()` | 左端の昇順で `(l, r)` を列挙 |
| `len()` / `is_empty()` | 保持する区間数 / 空判定 |
| `clear()` | 全区間を削除 |

空区間の追加・削除は何も変更せず、`l > r` は panic します。端点に数値型の最小値・最大値も使えますが、右端を含まないためその型の最大値自体を覆うことはできません。端点の加減算や番兵値は使わず、独自の順序型も使用できます。重複追加は登録数を増やさず、削除は指定範囲を集合から取り除きます。

区間数を `n`、操作で影響する区間数を `k` として、追加・削除は `O((k + 1) log(n + 1))`、包含判定は `O(log(n + 1))`、空集合の作成・区間数・空判定は `O(1)`、全区間の列挙・全消去は `O(n)` です。保持空間は `O(n)` で、更新中に一時的に保持する端点は `O(1)` 個です。

### BinaryTrie

`u64` 全域を扱う 64 ビットの Binary Trie です。重複を含む整数の集合を管理します。

```rust
use cp_data_structure::binary_trie::BinaryTrie;

let mut trie = BinaryTrie::new();
trie.insert(5);
trie.insert(5);
trie.insert(10);
assert_eq!(trie.count(5), 2);
assert_eq!(trie.count_less(5), 2); // 5 以下
assert_eq!(trie.count_greater(5), 3); // 5 以上
assert_eq!(trie.min_xor(3), Some(6)); // 5 ^ 3
assert_eq!(trie.max_xor(3), Some(9)); // 10 ^ 3
assert!(trie.remove(5));
assert_eq!(trie.count(5), 1);
```

| API | 説明 |
| --- | --- |
| `new()` / `default()` | 空の Binary Trie を作成 |
| `insert(value)` | 1 件追加 |
| `remove(value)` | 1 件削除し、存在した場合 `true` |
| `count(value)` / `contains(value)` | 登録数 / 存在判定 |
| `count_less(value)` / `count_greater(value)` | 指定値以下 / 以上の個数。等しい値と重複登録を含む |
| `min_xor(x)` / `max_xor(x)` | 登録値との XOR の最小値 / 最大値。空なら `None` |
| `len()` / `is_empty()` | 重複込みの要素数 / 空判定 |
| `clear()` | 全要素と内部ノードを削除 |

`min_xor` / `max_xor` が返すのは XOR の計算結果です。探索・挿入・削除は `O(64)` 時間です（挿入はならし）。検索・削除の作業空間は `O(1)` です。空の構築・要素数・空判定・全消去は `O(1)` 時間です（連続領域の確保・解放を 1 操作とします）。削除済みの経路は再利用のため保持するため、空間は過去に挿入した異なる値の数を `D` として `O(1 + 64D)` です。`clear()` で内部ノードを解放できます。

### ArbitraryBinaryTrie

64 ビットを超える非負整数を扱う任意長の Binary Trie です。上位ビットから並べた `&[bool]` を渡します。ビット幅は挿入時に自動で拡張され、異なる長さの値を混在できます。外部クレートは不要です。

```rust
use cp_data_structure::arbitrary_binary_trie::ArbitraryBinaryTrie;

let mut trie = ArbitraryBinaryTrie::new();
let mut large = vec![false; 201];
large[0] = true; // 2^200
trie.insert(&large);
trie.insert(&[true]); // 1
trie.insert(&[false, true]); // 先頭の 0 は無視するので、これも 1

assert_eq!(trie.count(&[true]), 2);
assert_eq!(trie.count_less(&[true]), 2); // 1 以下
assert_eq!(trie.count_greater(&[true]), 3); // 1 以上
assert_eq!(trie.min_xor(&[]), Some(vec![true])); // 1 XOR 0
assert_eq!(trie.max_xor(&[]), Some(large.clone()));
assert!(trie.remove(&large));
```

- `new()` / `default()`、`len()` / `is_empty()`、`clear()` を提供します。
- `insert(bits)` / `remove(bits)` は 1 件ずつ追加・削除します。`remove` は存在した場合に `true` を返します。
- `count(bits)` / `contains(bits)` は先頭の 0 を無視して登録数・存在を判定します。空スライスと 0 だけの列は数値 0 です。
- `count_less(bits)` / `count_greater(bits)` は指定値以下 / 以上の個数を返します。どちらも等しい値と重複登録を含みます。時間 `O(L + W)`、追加空間 `O(1)` です。
- `min_xor(x)` / `max_xor(x)` は XOR の数値としての最小値・最大値を `Option<Vec<bool>>` で返します。空の集合では `None`、結果が 0 なら `Some(vec![])`、それ以外は先頭の 0 を除いた上位ビット順です。登録値より長い検索値も使えます。
- 入力長を `L`、過去に挿入した値の最大有効ビット幅を `W` として、挿入・削除・検索・XOR 検索は `O(L + W)` 時間です（挿入はならし）。XOR の追加空間は `O(L + W)`、その他の検索・削除は `O(1)` です。空の構築・要素数・空判定・全消去は `O(1)` 時間です（連続領域の確保・解放を 1 操作とします）。
- 過去に挿入した異なる値の数を `D` として空間は `O(1 + D * W)`。削除済みの経路は保持し、`clear()` で内部ノードとビット幅をリセットします。

### Trie / SequenceTrie

Unicode の `char` 単位で文字列を管理する Trie 木です。重複登録と空文字列に対応し、Unicode の正規化は行いません。

```rust
use cp_data_structure::trie::Trie;

let mut trie = Trie::new();
trie.insert("app");
trie.insert("apple");
trie.insert("app");
assert_eq!(trie.count("app"), 2);
assert_eq!(trie.count_less("app"), 2); // 辞書順で "app" 以下
assert_eq!(trie.count_greater("app"), 3); // 辞書順で "app" 以上
assert_eq!(trie.prefix_count("ap"), 3);
assert_eq!(trie.prefix_counts("apply"), [3, 3, 3, 1, 0]);
assert!(trie.starts_with("ap"));
assert!(!trie.contains("ap"));
assert!(trie.remove("app"));
assert_eq!(trie.count("app"), 1);
```

| API | 説明 |
| --- | --- |
| `new()` / `default()` | 空の Trie を作成 |
| `insert(word)` | 文字列を 1 件追加 |
| `remove(word)` | 完全一致する文字列を 1 件削除し、存在した場合 `true` |
| `count(word)` / `contains(word)` | 完全一致する登録数 / 存在判定 |
| `count_less(word)` / `count_greater(word)` | 辞書順で指定文字列以下 / 以上の個数。等しい文字列と重複登録を含む |
| `prefix_count(prefix)` / `starts_with(prefix)` | 接頭辞に一致する登録数 / 存在判定 |
| `prefix_counts(word)` | 長さ 1 から順に各接頭辞に一致する登録数を `Vec<usize>` で返す。重複を含む |
| `len()` / `is_empty()` | 重複込みの文字列数 / 空判定 |
| `clear()` | 全文字列と内部ノードを削除 |

`Trie` は `SequenceTrie<str>` の別名で、文字列の引数は `&str` です。`SequenceTrie<[T]>` は `T: Ord + Clone` のスライスを受け取り、同じ API で要素単位の接頭辞・辞書順を扱います。新しい辺を作るときだけ要素を複製します。独自の列型では `cp_data_structure::trie::TrieKey` の `symbols()` で先頭から順に要素を返します。

```rust
use cp_data_structure::trie::SequenceTrie;

let mut trie = SequenceTrie::<[u16]>::new();
trie.insert(&[1, 300]);
trie.insert(&[1, 500]);
assert_eq!(trie.prefix_count(&[1]), 2);
assert_eq!(trie.count_less(&[1, 400]), 1);
```

文字列とスライスのどちらも以下の計算量で、`L` は文字数またはスライスの要素数です。空の接頭辞はすべての登録文字列に一致し、空の Trie では `starts_with("")` も `false` です。

`prefix_counts` は入力を一度たどり、一致する登録がない接頭辞には 0 を返します。空文字列の結果は空のベクタです。文字数を `L`、最大分岐数を `B` として、時間は `O(1 + L log(B + 2))`、長さ `L` の戻り値を除く追加空間は `O(1)` です。

`count_less` / `count_greater` の比較順序は Rust の `str` の辞書順と同じです。空文字列は最小で、接頭辞はそれを延長した文字列より小さくなります。言語固有の照合や Unicode 正規化は行いません。これらの操作は各経路の分岐を集計するため、時間 `O(1 + L * (B + 1))`、追加空間 `O(1)` です。

文字数を `L`、最大分岐数を `B` として、完全一致・接頭辞の検索と挿入・削除は `O(1 + L log(B + 2))` 時間です（挿入はならし）。空の構築・要素数・空判定は `O(1)` 時間です。過去に登録した異なる接頭辞数を `P` とすると、削除後も経路を保持するため、保持空間と `clear()` の時間は `O(1 + P)` です。

### ImplicitTreap

添字で操作する列を treap で管理します。半開区間 `[l, r)` の遅延反転に対応しています。

```rust
use cp_data_structure::implicit_treap::ImplicitTreap;

let mut treap: ImplicitTreap<_> = (0..5).collect();

treap.insert(2, 99);
assert_eq!(treap.to_vec(), vec![0, 1, 99, 2, 3, 4]);

treap.reverse(1, 5);
assert_eq!(treap.to_vec(), vec![0, 3, 2, 99, 1, 4]);

assert_eq!(treap.get(2), Some(&2));
assert!(treap.set(2, 20));
assert_eq!(treap.remove(3), Some(99));
assert_eq!(treap.into_vec(), vec![0, 3, 20, 1, 4]);
```

主な API:

| API | 説明 |
| --- | --- |
| `new()` | 空の treap を作成 |
| `with_seed(seed)` | 優先度生成 seed を指定して作成 |
| `len()` / `is_empty()` | 要素数・空判定 |
| `push_front(value)` / `push_back(value)` | 先頭・末尾へ追加 |
| `insert(index, value)` | `index` の位置へ挿入 |
| `remove(index)` | `index` の要素を削除して `Option<T>` を返す |
| `get(index)` / `get_mut(index)` | `index` の参照・可変参照を取得 |
| `set(index, value)` | `index` の値を更新し、成功時 `true` |
| `reverse(l, r)` | 半開区間 `[l, r)` を反転 |
| `to_vec()` | 現在の列を `Vec<T>` として複製 |
| `into_vec()` | treap を消費して `Vec<T>` を返す |
| `clear()` | 空にする |

木の高さを `h`、要素数を `n` とします。

- 空の構築・要素数・空判定は時間・追加空間ともに `O(1)` です。
- 両端への追加、挿入・削除、参照・更新、区間反転は時間・スタックともに `O(h)` です。操作列が優先度から独立なら高さは期待 `O(log(n + 1))`、最悪 `O(n)` です。
- iterator・`Vec` からの構築は挿入を繰り返すため期待 `O(n log(n + 1))`、最悪 `O(n²)` 時間です。`extend` で `m` 個追加すると期待 `O(m log(n + m + 1))` 時間です。
- 保持空間は `O(n)` です。`to_vec`・`into_vec`・複製・全消去は `O(n)` 時間、スタックは `O(h)`、ベクタや複製の結果は `O(n)` 空間です。

注意:

- `insert(index, value)` は `index <= len`、`reverse(l, r)` は `l <= r <= len` を満たさない場合 panic します。
- `get` / `get_mut` は遅延反転を伝播するため `&mut self` を取ります。
- `to_vec` は `T: Clone` が必要です。`into_vec` は `T: Clone` 不要です。

### LazyReversibleRbst

列を randomized binary search tree（RBST）で管理します。要素の挿入・削除に加え、半開区間 `[l, r)` への作用、区間積、区間反転を扱えます。順方向と逆方向の区間積を保持するため、文字列連結や写像合成のような非可換モノイドにも対応します。

次は、区間加算と区間和を扱う例です。

```rust
use cp_data_structure::lazy_reversible_rbst::{
    LazyReversibleRbst, LazyReversibleRbstSpec,
};

struct RangeAddRangeSum;

impl LazyReversibleRbstSpec for RangeAddRangeSum {
    type Value = i64;
    type Action = i64;

    fn identity() -> Self::Value {
        0
    }

    fn combine(left: &Self::Value, right: &Self::Value) -> Self::Value {
        left + right
    }

    fn apply(action: &Self::Action, value: &Self::Value, len: usize) -> Self::Value {
        value + action * len as i64
    }

    fn compose(new: &Self::Action, old: &Self::Action) -> Self::Action {
        new + old
    }
}

let mut tree: LazyReversibleRbst<RangeAddRangeSum> = (1..=5).collect();

assert_eq!(tree.fold(0, 5), 15);
tree.apply(1, 4, 10);
assert_eq!(tree.all_prod(), 45);

tree.reverse(1, 5);
assert_eq!(tree.to_vec(), vec![1, 5, 14, 13, 12]);

let mut suffix = tree.split_off(3);
assert_eq!(tree.to_vec(), vec![1, 5, 14]);
assert_eq!(suffix.to_vec(), vec![13, 12]);

tree.append(&mut suffix);
assert!(suffix.is_empty());
```

`LazyReversibleRbstSpec` は、値のモノイドと区間作用を定義します。`Value` と `Action` は `Clone` を実装する必要があり、次の規則を満たす必要があります。

- `combine` は結合的で、`identity()` はその左右単位元です。
- `apply(f, combine(x, y), x_len + y_len)` は `combine(apply(f, x, x_len), apply(f, y, y_len))` と等しくなります。
- `compose(new, old)` は `old` を適用した後に `new` を適用する作用を返します。すなわち `apply(compose(new, old), x, len) = apply(new, apply(old, x, len), len)` です。
- `compose` は結合的です。
- `apply` は列の反転と可換でなければなりません。同じ作用を各要素へ一様に適用する区間加算・区間代入・アフィン変換などを想定しています。

これらの規則はコンパイラでは検査されません。

主な API:

| API | 説明 |
| --- | --- |
| `new()` / `with_seed(seed)` | 空の RBST を作成。`with_seed` は乱数 seed を指定 |
| `from_iter_with_seed(iter, seed)` | iterator から指定 seed で構築 |
| `len()` / `is_empty()` | 要素数・空判定 |
| `push_front(value)` / `push_back(value)` | 先頭・末尾へ追加 |
| `insert(index, value)` | `index` の位置へ挿入 |
| `remove(index)` | `index` の要素を削除して `Option<Value>` を返す |
| `get(index)` | `index` の要素への参照を `Option` で返す |
| `set(index, value)` | `index` の値を更新し、成功時 `true` |
| `fold(l, r)` / `prod(l, r)` | `[l, r)` の区間積を返す。`prod` は `fold` の別名 |
| `all_prod()` | 列全体の積を返す |
| `apply(l, r, action)` | `[l, r)` の全要素へ作用を適用 |
| `reverse(l, r)` / `reverse_all()` | 指定区間・列全体を反転 |
| `split_off(index)` | `[index, len)` を分離して新しい RBST として返す |
| `append(other)` | `other` の全要素を末尾へ移動し、`other` を空にする |
| `to_vec()` / `into_vec()` | 現在の列を `Vec<Value>` として返す |
| `clear()` | 空にする |

期待計算量（`LazyReversibleRbstSpec` の各演算と `Value` / `Action` の clone を `O(1)` とした場合）:

- `new` / `len` / `is_empty` / `all_prod` / `reverse_all`: `O(1)`
- 挿入・削除・参照・更新・区間積・区間作用・区間反転・`split_off`: 期待 `O(log n)`
- `append`: 2 つの列の合計長を `n` として期待 `O(log n)`
- iterator または `Vec` からの構築、`to_vec` / `into_vec` / `clone` / `clear` は `O(n)` 時間です。`extend` は末尾追加を繰り返すため、`m` 個の追加で期待 `O(m log(n + m + 1))` 時間です。
- 保持空間、構築時の追加空間、ベクタ・複製の結果は `O(n)` です。再帰スタックは木の高さに比例し、期待 `O(log(n + 1))`、最悪 `O(n)` です。

注意:

- すべての区間は半開区間 `[l, r)` です。`l <= r <= len` を満たさない場合、`fold` / `prod` / `apply` / `reverse` は panic します。
- 空区間では `fold` / `prod` は `identity()` を返し、`apply` / `reverse` は何もしません。
- `insert(index, value)` と `split_off(index)` は `index <= len` を満たさない場合 panic します。
- 範囲外の `get` / `remove` は `None`、`set` は `false` を返します。
- `get` / `fold` / `prod` / `to_vec` は遅延操作を伝播することがあるため `&mut self` を取ります。
- `new()` は固定 seed を使うため、同じ操作列に対する木の形は再現可能です。期待計算量は擬似乱数列と操作列が独立であることを仮定します。
- 木が偏った場合、通常は対数時間の単一操作に最悪 `O(n)` 時間かかります。

### WeightedDsu

重み付き Union-Find です。`merge(x, y, w)` は `weight(y) = weight(x) + w` となるように集合を併合します。

```rust
use cp_data_structure::weighted_dsu::WeightedDsu;

let mut dsu = WeightedDsu::<i64>::new(4);

assert!(dsu.merge(0, 1, 2)); // weight(1) = weight(0) + 2
assert!(dsu.merge(1, 2, 3)); // weight(2) = weight(1) + 3

assert_eq!(dsu.diff(0, 2), Some(5));
assert_eq!(dsu.diff(2, 0), Some(-5));
assert!(dsu.same(0, 2));
assert_eq!(dsu.size(0), 3);
assert_eq!(dsu.diff(0, 3), None);
```

主な API:

| API | 説明 |
| --- | --- |
| `new(size)` | `size` 個の要素で初期化 |
| `find(x)` | 根を返す |
| `weight(x)` | 根から `x` までの重みを返す |
| `diff(x, y)` | 同じ集合なら `weight(y) - weight(x)` を返す |
| `same(x, y)` | 同じ集合か判定 |
| `merge(x, y, w)` | `weight(y) = weight(x) + w` として併合 |
| `size(x)` | `x` を含む集合のサイズ |

初期化は時間・保持空間ともに `O(n)` です。その他の各操作はならし `O(α(n))` 時間、経路圧縮に使うスタックは最悪 `O(log(n + 1))` です。

型 `T` は `Clone + Default + Add + Sub + Neg` を満たし、加法について可換群をなし、`Default` が 0 を表す必要があります。中間値も型の範囲内で使用してください。

## Graph

### topological_sort

有向グラフの隣接リストを参照で受け取り、各辺の始点が終点より前に現れる頂点順序を返します。

```rust
use cp_graph::topological_sort;

let graph = vec![vec![1, 2], vec![3], vec![3], vec![]];
assert_eq!(topological_sort(&graph), Some(vec![0, 1, 2, 3]));
assert_eq!(topological_sort(&[vec![1], vec![0]]), None);
```

- 引数: `graph: &[Vec<usize>]`。`graph[v]` に頂点 `v` からの行き先を登録します。頂点番号は 0 始まりです。
- 戻り値: `Option<Vec<usize>>`。DAG なら全頂点を 1 回ずつ含む順序、閉路があれば `None`。空グラフは `Some(vec![])` です。
- 非連結グラフ・多重辺にも対応します。自己ループは閉路として扱い、範囲外の行き先は panic します。
- 最初の入次数 0 の頂点は番号順にキューへ追加し、その後は隣接リストの順に処理します。同じ入力では同じ結果になりますが、辞書順最小は保証しません。
- Kahn 法による時間 `O(V + E)`、追加空間 `O(V)`。再帰を使わず、入力を変更しません。

### rooted_tree

無向木の隣接リスト `Vec<Vec<usize>>` と根のインデックスを受け取り、親の配列と根から葉への幅優先順序を返します。

```rust
use cp_graph::rooted_tree;

let tree = vec![vec![1, 2], vec![0, 3], vec![0], vec![1]];
let (parent, order) = rooted_tree(&tree, 0);
assert_eq!(parent, vec![0, 0, 0, 1]);
assert_eq!(order, vec![0, 1, 2, 3]);
```

- 引数: `tree: &[Vec<usize>]`, `root: usize`。各辺は両方向に 1 回ずつ登録します。
- 戻り値: `(Vec<usize>, Vec<usize>)`。`parent[v]` は頂点 `v` の親で、根の親は根自身です。
- `order` は全頂点を根からの深さが浅い順に並べます。同じ深さでは隣接リストからの発見順です。根から葉への個別の経路一覧ではなく、全頂点の走査順序です。
- `order.iter().rev()` を使うと子から親への順序になり、部分木の集計などの木 DP に利用できます。
- 空グラフ、範囲外の頂点、無向木でない入力は panic します。
- 時間・追加空間は `O(n)`。再帰を使わないため、深い木にも対応します。

### FunctionalGraph

各頂点からちょうど 1 本の辺が出る有向グラフです。`next[v]` を頂点 `v` の行き先として構築します。

```rust
use cp_graph::FunctionalGraph;

let graph = FunctionalGraph::new(vec![1, 2, 1, 4, 3, 4, 6]);
assert_eq!(graph.cycles(), vec![vec![1, 2], vec![3, 4], vec![6]]);
assert_eq!(graph.next(0), 1);
```

- `new(next: Vec<usize>)`: 構築。頂点番号は `0..next.len()` で、範囲外の行き先は panic します。空グラフも扱えます。
- `cycles() -> Vec<Vec<usize>>`: すべてのサイクルを返します。流入するだけの頂点は含みません。
- 各サイクルは最小の頂点番号から辺の向きに並び、末尾に始点を重複させません。サイクル同士は最小頂点番号の昇順です。自己ループは要素 1 個の列になります。
- `next(vertex)`: 行き先を返します。範囲外の頂点は panic します。
- `len()` / `is_empty()`: 頂点数 / 空判定。
- 計算量: 構築は入力を検査するため `O(n)` 時間、入力ベクタをそのまま保持するため作業空間は `O(1)` です。サイクル抽出は時間・追加空間ともに `O(n)`、各アクセサは時間・追加空間ともに `O(1)` です。

### dijkstra

`Vec<Vec<(usize, T)>>` の隣接リストと始点を受け取り、各頂点への最短距離を `Vec<T>` で返します。各要素は `(行き先の頂点, コスト)` です。

```rust
use cp_graph::dijkstra;

let graph = vec![vec![(1, 4), (2, 1)], vec![], vec![(1, 2)], vec![]];
assert_eq!(dijkstra(&graph, 0), vec![0, 3, 1, usize::MAX]);
```

- 引数: `graph: &[Vec<(usize, T)>]`, `start: usize`（Vec は `&graph` で渡せます）。`T: DijkstraCost` で、すべての符号付き・符号なしプリミティブ整数型に対応します。コストは非負である必要があります。独自のコスト型では `DijkstraCost: Clone + Ord` を実装します。
- 空の辺リストなど型を推論できない場合は `dijkstra::<usize>(&graph, root)` と指定してください。型の指定がない整数リテラルは Rust の通常の推論に従うため、`usize` の距離が必要な場合は入力や型引数に明記してください。
- 頂点番号は 0 始まり、コストは非負整数です。無向グラフでは両方向の辺を登録してください。
- 到達不能、または距離が `T::MAX` 以上の場合は `T::MAX` を返します。加算は飽和演算です。
- 始点や辺の行き先が範囲外、またはコストが負の場合は panic します。空グラフも始点が存在しないため panic します。
- 計算量: 時間 `O(V + E log(E + 1))`、追加空間 `O(V + E)`

## Grid

### neighbors4 / neighbors8

グリッド境界内の近傍座標を返します。

```rust
use cp_grid::{neighbors4, neighbors8};

assert_eq!(neighbors4(0, 0, 3, 3), vec![(0, 1), (1, 0)]);

let n8 = neighbors8(1, 1, 3, 3);
assert_eq!(n8.len(), 8);
assert!(n8.contains(&(0, 0)));
assert!(n8.contains(&(2, 2)));
```

- 引数: `(r, c, h, w)`
- 戻り値: `Vec<(usize, usize)>`
- 候補が 4 個または 8 個なので、時間・戻り値を含む追加空間はともに `O(1)` です。

## Math

### convert_base

2 から 36 進数までの基数変換を行います。入力は `Display` 実装型を受け取れます。

```rust
use cp_math::base_conversion::convert_base;

assert_eq!(convert_base("255", 10, 16).unwrap(), "ff");
assert_eq!(convert_base("ff", 16u8, 10usize).unwrap(), "255");
assert_eq!(convert_base(-10, 10, 2).unwrap(), "-1010");
```

- パス: `cp_math::base_conversion::convert_base`
- 変換元・変換先の基数はそれぞれ `TryInto<u32>` を満たす型で、値は `2..=36` です。
- 不正な基数や文字がある場合は `Err(&'static str)` を返します。
- `Display` による文字列化後の入力長を `L` バイト、出力桁数を `D` とすると、反復除算の時間は `O(L(D + 1))`、追加空間は `O(L + D)` です。

### Combination

`Combination<T = u64>` は階乗と逆階乗を前計算して、素数 mod 上の `nCr`、`nPr`、`nHr` を型 `T` で返します。`T: Clone + TryInto<u128> + TryFrom<u128>` で、`u32`・`usize`・`i64`・`u128` などの整数型に対応します。

```rust
use cp_math::combinations::Combination;

const MOD: u64 = 1_000_000_007;
let comb = Combination::new(100, MOD);

assert_eq!(comb.n_c_r(5, 2), 10);
assert_eq!(comb.n_p_r(5, 2), 20);
assert_eq!(comb.n_h_r(3, 2), 6);
assert_eq!(comb.fact(5), 120);
```

- パス: `cp_math::combinations::Combination`
- `modulo` は Fermat の小定理で逆元を計算するため、素数を指定してください。
- `new(max_n, modulo)` で `0..=max_n` まで前計算します。`modulo >= 2` かつ `max_n < modulo` が必要です。負の法、この条件を満たさない入力、または表の長さが `usize` に収まらない場合は panic します。素数判定は行いません。
- 例: `Combination::<usize>::new(100, 1_000_000_007)`。法と戻り値は同じ型です。内部では `u128` を使い、積が収まらない場合は繰り返し加算によって桁あふれを避けます。

計算量:

- 前計算: `O(max_n + log modulo)` 回の剰余乗算、空間 `O(max_n)`。
- 各クエリの追加空間は `O(1)`。`fact` / `inv_fact` は `O(1)` 時間、それ以外は `O(1)` 回の剰余乗算。
- 剰余乗算は積が `u128` に収まる場合 `O(1)`、収まらない場合 `O(log modulo)`。

### gcd / lcm

整数型の最大公約数・最小公倍数を計算します。

```rust
use cp_math::numeric::{gcd, lcm, GCD};

assert_eq!(gcd(12u64, 18), 6);
assert_eq!(lcm(12u64, 18), 36);
assert_eq!(12usize.gcd(18), 6);
assert_eq!(12usize.lcm(18), 36);
```

- パス: `cp_math::numeric::{gcd, lcm, GCD}`
- 対応型: `u8`, `u16`, `u32`, `u64`, `u128`, `usize`, `i8`, `i16`, `i32`, `i64`, `i128`, `isize`

プリミティブ整数の両関数と同名のトレイトメソッドは、ユークリッドの互除法により時間 `O(1 + log(1 + min(|a|, |b|)))`、追加空間 `O(1)` です。

### is_prime

決定的 Miller-Rabin 法で整数が素数かどうかを判定します。

```rust
use cp_math::primality_test::is_prime;

assert!(is_prime(1_000_000_007u64));
assert!(!is_prime(91));
assert!(!is_prime(-7));
```

- `is_prime<T>(n: T) -> bool` は素数なら `true` を返します。負数・0・1 は `false` です。
- `T: PartialOrd + TryInto<u64> + TryFrom<u64>`。2 を表現できない型や、2 以上で `u64` に変換できない値を渡すと panic します。
- `u64` 全域で判定でき、積は `u128` で計算します。時間は `n >= 2` で `O(log n)`、それ以外で `O(1)`、追加空間は `O(1)` です。

### prime_factorize

決定的 Miller-Rabin 素数判定と Pollard's Rho 法を使って、正の整数を素因数分解します。素因数は入力と同じ整数型で返します。

```rust
use cp_math::prime_factorization::prime_factorize;

assert_eq!(prime_factorize(360u16), vec![(2u16, 3), (3, 2), (5, 1)]);
assert_eq!(prime_factorize(1), vec![]);
```

- `prime_factorize<T>(n: T) -> Vec<(T, u32)>`。素因数は昇順です。
- `T: TryInto<u64> + TryFrom<u64>`。対応範囲は `1..=u64::MAX` で、範囲外や型変換に失敗する場合は panic します。1 の結果は空です。大きな整数リテラルには `u64` などの型を明示してください。
- 素数判定は `u64` 全域で決定的で、1 回あたり `O(log n)` 回の剰余演算を行います。重複込みの素因数の個数を `k`、Pollard の ρ 法で多項式を評価した総回数を `R` とすると、全体は GCD とソートを含めて時間 `O((k + R + 1) log(n + 1) + k log(k + 1))`、追加空間 `O(1 + k)` です。`R` は因数と再試行回数に依存します。ρ 法の写像をランダムとみなすと、最小素因数 `p` を見つける評価回数の目安は `O(√p)`、同程度の大きさの 2 素数の積なら `O(n^(1/4))` です。

### enumerate_primes

エラトステネスの篩を使い、指定値以下の素数を列挙します。

```rust
use cp_math::prime_enumeration::enumerate_primes;

assert_eq!(enumerate_primes(10u32), vec![2u32, 3, 5, 7]);
assert_eq!(enumerate_primes(1), vec![]);
```

- `enumerate_primes<T>(n: T) -> Vec<T>`。上限と同じ整数型で素数を昇順に返します。負数を含む 2 未満の上限では空です。
- `T: PartialOrd + TryInto<usize> + TryFrom<usize>`。2 を表現できる型を使用してください。篩に必要な長さ `n + 1` が `usize` に収まらない場合や、素数を入力型に戻せない場合は panic します。
- 計算量: 時間 `O(n log log n)`、空間 `O(n)`

## Utils

### yes_no / yes_no_custom

bool を `"Yes"` / `"No"` などの文字列へ変換します。マクロ版はそのまま `println!` します。

```rust
use cp_utils::{yes_no, yes_no_custom};

assert_eq!(yes_no(true), "Yes");
assert_eq!(yes_no(false), "No");
assert_eq!(yes_no_custom(true, "YES", "NO"), "YES");

cp_utils::yes_no!(true);
cp_utils::yes_no_custom!(false, "Possible", "Impossible");
```

関数:

- `yes_no(b) -> &'static str`
- `yes_no_custom<T: ?Sized>(b, yes: &T, no: &T) -> &T`。文字列・スライスなど、選んだ値の参照を返します。`&String` と `&str` を混在させる場合は `yes_no_custom::<str>(b, &label, "No")` と指定できます。両関数とも時間・追加空間は `O(1)` です。

マクロ:

- `yes_no!(b)`: `Yes` または `No` を出力
- `yes_no_custom!(b, yes, no)`: 指定文字列を出力

固定文字列の `yes_no!` は時間・追加空間ともに `O(1)` です。`yes_no_custom!` で長さ `L` バイトの文字列を表示する時間は `O(L + 1)`、追加空間は `O(1)` です。独自型の表示コストはその `Display` 実装に従います。
