// 公開リポジトリ：https://github.com/NakLon131/AtCoder_Rust
/*
書き出し用メモ

問題概要：


出力するもの確認：
- 総和、最大値、最小値、個数、辞書順、全列挙

考察ポイント：
- グラフやべん図で表現する
- 操作順、入力順の入れ替えが可能か？
- オンラインで結果を出力する必要があるか？
- 貪欲法(前から、後ろから、大きい順、小さい順)で必ず導けるか？
- 特殊な制約がないか？
  - 極端に小さい制約
  - 変な問題設定(N+1頂点のグラフ)
- 答えの上限や下限はどうなるか？
- 後ろから操作した方が楽か？
- 答えを決め打ちすると楽に解けないか？
- 複数の問題に切り分け可能か？
- シミュレーションで解くはなるべく避ける
- 複雑な実装をしていないか？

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