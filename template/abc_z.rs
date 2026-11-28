// 公開リポジトリ：https://github.com/NakLon131/AtCoder_Rust
/*
書き出し用メモ　思いついたことを書き出す

1. 問題概要を把握する
- どんな問題か
- 入力は何か
- 出力するもの(総和、最大値、最小値、個数、辞書順、全列挙)

2. 愚直解法を考える
- ざっくりシンプルな解法を考える
  - 何を高速化する必要があるか

3. 解法が思いつきにくい場合
- 入力の制約に注目する(順列、bit全探索等)
- 特殊な制約がないか？
- 操作順、入力順の入れ替えが可能か？
  - 後ろから考える、値が小さい順(大きい順)
- 同じものをまとめられないか
  - 種類毎にまとめる、ランレングス圧縮等
- 単調増加や単調減少になっているものがないか
  - 答えを決め打ちすると楽に解けないか？
- グラフやべん図で表現する
- 数直線で考える
- 答えの上限や下限はどうなるか？
- 物の見方を変えてみる
- 余事象、包除原理が使えるかを考える

4. イメージが固まったらコードに落とす

- 計算量問題ないか
- シンプルな実装にできるか
  - シミュレーションはなるべく避ける

5. ひととおりコードが書けたらチェック

- 自分が書いたコードを見直す
- 考察したことが反映できているか
  - 間違っている箇所に気づいたら、コメントを入れることを推奨
  - WAの場合、経験則上、条件や数え方による考慮漏れが多い
- 境界値に注意する
  - 0や1等の極小ケース
  - 全部や全く選ばない、一つだけ選択等のケース
*/
fn main() {
    
}


// const MOD93: usize = 998244353;
// const MOD17: usize = 1000000007;
// const INV2: usize = 499122177; // MOD93の剰余世界では、1/2の代わりにこれを掛ける
// const INF: usize = 1 << 60;
// const D: [(usize, usize); 4] = [(!0, 0), (0, !0), (1, 0), (0, 1)]; // 上左下右
// fn us(x: i32) -> usize { x as usize }

// 文字の定義
// const CHAR_SZ: usize = 26;
// const UPPER_A_ASCII : usize = 0x41;
// const UPPER_Z_ASCII : usize = UPPER_A_ASCII + SZ - 1;
// const LOWER_A_ASCII : usize = 0x61;
// const LOWER_Z_ASCII : usize = LOWER_A_ASCII + SZ - 1;

// #[allow(unused)]
// #[derive(PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
// struct Pos {
//     x: usize,
//     y: usize,
// }
// #[allow(unused)]
// enum Direction {
//     UP = 0,
//     LEFT = 1,
//     DOWN = 2,
//     RIGHT = 3,
// }

// library
#[allow(unused)]
use std::{
    println, print,
    mem::swap,
    cmp::min, cmp::max,
    cmp::Reverse,
    collections::HashSet, collections::BTreeSet,
    collections::HashMap, collections::BTreeMap,
    collections::BinaryHeap,
    collections::VecDeque,
    iter::FromIterator,
};

// -- atcoder/Yuki --
#[allow(unused)]
// use proconio::{input, marker::Chars, marker::Usize1};
use proconio::{input, input_interactive, marker::Chars, marker::Usize1};

// -- atcoder-only --
#[allow(unused)]
use itertools::Itertools;
#[allow(unused)]
use num::{integer::gcd, integer::lcm, Signed};
#[allow(unused)]
use num_integer::Roots;// 通常の平方根
#[allow(unused)]
use superslice::Ext;
#[allow(unused)]
use rand::Rng;
// let mut rng = rand::thread_rng();
// let n = rng.gen_range(1, 1000);