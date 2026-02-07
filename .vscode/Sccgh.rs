// 強連結成分分解
// グラフを閉路ごとのグループに分解する(サイズが2以上なら閉路)
struct Sccph {
    n: usize, // 頂点数
    uv: Vec<Vec<usize>>, // 有向辺
    rev_uv: Vec<Vec<usize>>, // 逆有向辺
}
impl Sccph {
    // 初期化
    pub fn new(n: usize) -> Self {
        let uv = vec![vec![0; 0]; n];
        let rev_uv = vec![vec![0; 0]; n];
        Sccph { n, uv, rev_uv}
    }
    pub fn add_edge(&mut self, u: usize, v: usize) {
        self.uv[u].push(v);
        self.rev_uv[v].push(u);
    }
    fn dfs(&mut self, cpos: usize, seen: &mut Vec<bool>, dfs_verb: &mut Vec<usize>) {
        seen[cpos] = true;
        let neighbors = self.uv[cpos].clone();
        for &npos in &neighbors {
            if seen[npos] { continue; }
            self.dfs(npos, seen, dfs_verb);
        }
        dfs_verb.push(cpos);
    }
    // 強連結成分分解を実行
    // 連結成分リストを返す
    // 得られる情報
    // 1.連結成分分解の個数と要素。自己ループ、閉路、隣の頂点のいずれか
    // 2.連結成分分解はトポロジカル順である。(根に近い順に並んでいる)
    fn rev_dfs(&mut self, cpos: usize, seen: &mut Vec<bool>, element: &mut Vec<usize>) {
        seen[cpos] = true;
        element.push(cpos);
        let neighbors = self.rev_uv[cpos].clone();
        for &npos in &neighbors {
            if seen[npos] { continue; }
            self.rev_dfs(npos, seen, element);
        }
    }
    fn get_cycle_list(&mut self) -> Vec<Vec<usize>> {
        // 閉路グループ
        let mut group = Vec::new();
        
        // DFSして帰りがけに見た順に頂点を記録(頂点0から調べる)
        let mut seen = vec![false; self.n];
        let mut verb = Vec::new();
        for spos in 0..self.n {
            if seen[spos] { continue; }
            self.dfs(spos, &mut seen, &mut verb);
        }

        // 逆DFSしてグループごとに頂点を分割する(DFSで見た記録した情報の逆順に調べる)
        let mut seen = vec![false; self.n];
        for &spos in verb.iter().rev() {
            let mut ret = Vec::new();
            self.rev_dfs(spos, &mut seen, &mut ret);
            group.push(ret);
        }
        group
    }  
}