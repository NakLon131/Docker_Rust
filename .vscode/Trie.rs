// Trie木 : 文字列の接頭辞を根付き木とするデータ構造
struct Trie {
    nodes: Vec<Node>, // ノードの集合。0番目はroot
}
struct Node {
    child: HashMap<char, usize>, // 次のノードのインデックス
    prefix_cnt: usize, // そのノードの接頭辞の個数
}
impl Node {
    fn new() -> Self {
        Self {
            child: HashMap::new(),
            prefix_cnt: 0,
        }
    }
}
impl Trie {
    fn new() -> Self {
        Self { 
            nodes: vec![Node::new()], 
        }
    }
    // 文字の挿入
    fn insert(&mut self, cur_id: &mut usize, c: char) {
        // キーなしの場合は、次のノード・行先を割り当てる
        if !self.nodes[*cur_id].child.contains_key(&c) {
            let next_id = self.nodes.len();
            self.nodes.push(Node::new());            
            self.nodes[*cur_id].child.insert(c, next_id);
        }
        // 次のノードへ進む
        let next_id = *self.nodes[*cur_id].child.get(&c).unwrap();
        self.nodes[next_id].prefix_cnt += 1;
        *cur_id = next_id;
    }
    // 接頭辞の探索
    #[allow(unused)]
    fn search_prefix(&mut self, cur_id: &mut usize, c: char) -> bool{
        // 文字が見つからない場合は接頭辞でない
        if !self.nodes[*cur_id].child.contains_key(&c) { return false; }
        let next_id = *self.nodes[*cur_id].child.get(&c).unwrap();

        // 接頭辞かどうかを判定して、ノードを更新
        if self.nodes[next_id].prefix_cnt < 2 { return false; }
        else { *cur_id = next_id; return true; }
    }
}
