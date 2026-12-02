use std::println;
use proconio::input;

fn main() {
    input! {
        q: usize,
        ts: [(usize, String); q],
    }

    // trie木の構築
    let mut tree = Trie::new();
    for &(_t, ref s) in &ts {
        let mut cur_id = 0;
        for c in s.chars() {
            tree.insert(&mut cur_id, c);
        }
    }

    // クエリ毎に実施して、接頭辞でない個数(部分木のサイズ)を出力
    for &(t, ref s) in &ts {
        if t == 1 {
            tree.query_x(&s.chars().collect());
        }
        else {
            tree.query_y(&s.chars().collect());
        }
        println!("{}", tree.nodes[0].subtree_sz);
    }
}

// Trie木 : 文字列の接頭辞を根付き木とするデータ構造
// 使用例：ABC353E 各文字列を先頭文字から1つずつノードを追加して、共通して通った回数を数える
struct Trie {
    nodes: Vec<Node>, // ノードの集合。0番目はroot
}
struct Node {
    child: std::collections::HashMap<char, usize>, // 次のノードのインデックス
    enabled_subtree: bool, // 部分木が有効か
    subtree_sz: usize, // 部分木のサイズ
}
impl Node {
    fn new() -> Self {
        Self { child: std::collections::HashMap::new(), enabled_subtree: true, subtree_sz: 0 }
    }
}
impl Trie {
    pub fn new() -> Self {
        Self { nodes: vec![Node::new()] }
    }
    // 文字の挿入
    pub fn insert(&mut self, cur_id: &mut usize, c: char) {
        // キーなしの場合は、次のノード・行先を割り当てる
        if !self.nodes[*cur_id].child.contains_key(&c) {
            let next_id = self.nodes.len();
            self.nodes.push(Node::new());            
            self.nodes[*cur_id].child.insert(c, next_id);
        }
        // 次のノードへ進む
        let next_id = *self.nodes[*cur_id].child.get(&c).unwrap();
        *cur_id = next_id;
    }
    // 接頭辞の探索
    #[allow(unused)]
    pub fn search_prefix(&mut self, cur_id: &mut usize, c: char) -> bool{
        // 文字が見つからない場合は接頭辞でない
        if !self.nodes[*cur_id].child.contains_key(&c) { return false; }
        let next_id = *self.nodes[*cur_id].child.get(&c).unwrap();

        // 接頭辞かどうかを判定して、ノードを更新
        if self.nodes[next_id].subtree_sz < 2 { return false; }
        else { *cur_id = next_id; return true; }
    }

    // クエリx時の探索
    fn query_x(&mut self, str: &Vec<char>) {
        let mut cur_id = 0;
        let mut path = vec![cur_id; 1];

        // trie木を探索
        for &c in str {
            let next_id = *self.nodes[cur_id].child.get(&c).unwrap();
            path.push(next_id);
            cur_id = next_id;

            // 無効化済みの頂点に来たら、処理不要なので抜ける
            if !self.nodes[cur_id].enabled_subtree { return; }
        }

        // 到達した頂点を無効化
        self.nodes[cur_id].enabled_subtree = false;

        // 切り離した部分木を親に伝搬
        let cnt = self.nodes[cur_id].subtree_sz;
        for pos in path {
            self.nodes[pos].subtree_sz -= cnt;
        }
    }

    // クエリy時の探索
    fn query_y(&mut self, str: &Vec<char>) {
        let mut cur_id = 0;
        let mut path = vec![cur_id; 1];

        // trie木を探索
        for &c in str {
            let next_id = *self.nodes[cur_id].child.get(&c).unwrap();
            path.push(next_id);
            cur_id = next_id;

            // 無効化済みの頂点に来たら、処理不要なので抜ける
            if !self.nodes[cur_id].enabled_subtree { return; }
        }

        // 追加した部分木を親に伝搬
        for pos in path {
            self.nodes[pos].subtree_sz += 1;
        }
    }
}
