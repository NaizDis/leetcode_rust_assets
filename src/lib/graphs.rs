use std::collections::{HashMap, HashSet, VecDeque};

use crate::lib::graphs;

// LeetCode #1971
pub fn valid_path(n: i32, edges: Vec<Vec<i32>>, source: i32, destination: i32) -> bool {
    if source == destination {
        return true;
    }

    //Adjacency List Using Hashmap
    let mut graph = HashMap::new();
    for ed in edges.iter() {
        graph.insert(ed[0], ed[1]);
    }

    let mut set = HashSet::new();
    set.insert(source);

    fn dfs(i: i32, destination: i32, graph: &HashMap<i32, i32>, set: &mut HashSet<i32>) -> bool {
        if i == destination {
            return true;
        }
        for &nigh in graph.get(&i) {
            if !set.contains(&nigh) {
                set.insert(nigh);
                if dfs(nigh, destination, graph, set) {
                    return true;
                }
            }
        }
        false
    }
    dfs(source, destination, &graph, &mut set)
}
// LeetCode #200
pub fn num_islands(mut grid: Vec<Vec<char>>) -> i32 {
    let (m, n) = (grid.len(), grid[0].len());
    let mut res = 0;

    fn dfs(i: i32, j: i32, m: i32, n: i32, grid: &mut Vec<Vec<char>>) {
        if i < 0 || i >= m || j < 0 || j >= n || grid[i as usize][j as usize] != '1' {
        } else {
            grid[i as usize][j as usize] = '0';
            dfs(i, j + 1, m, n, grid);
            dfs(i + 1, j, m, n, grid);
            dfs(i, j - 1, m, n, grid);
            dfs(i - 1, j, m, n, grid);
        }
    }

    for i in 0..m {
        for j in 0..n {
            if grid[i][j] == '1' {
                res += 1;
                dfs(i as i32, j as i32, m as i32, n as i32, grid.as_mut());
            }
        }
    }
    res
}
// LeetCode #695
pub fn max_area_of_island(mut grid: Vec<Vec<i32>>) -> i32 {
    let (m, n) = (grid.len(), grid[0].len());
    let mut res = 0;

    fn dfs(i: i32, j: i32, m: i32, n: i32, grid: &mut Vec<Vec<i32>>) -> i32 {
        if i < 0 || i >= m || j < 0 || j >= n || grid[i as usize][j as usize] != 1 {
            0
        } else {
            grid[i as usize][j as usize] = 0;
            1 + dfs(i, j + 1, m, n, grid)
                + dfs(i + 1, j, m, n, grid)
                + dfs(i, j - 1, m, n, grid)
                + dfs(i - 1, j, m, n, grid)
        }
    }

    for i in 0..m {
        for j in 0..n {
            if grid[i][j] == 1 {
                res = res.max(dfs(i as i32, j as i32, m as i32, n as i32, grid.as_mut()));
            }
        }
    }
    res
}
// LeetCode #207
pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
    let mut graph: HashMap<i32, Vec<i32>> = HashMap::new();
    for ed in prerequisites.iter() {
        graph
            .entry(ed[0])
            .and_modify(|e| e.push(ed[1]))
            .or_insert(vec![ed[1]]);
    }
    #[derive(Debug, Clone, Copy)]
    enum State {
        VISITING,
        VISITED,
        UNVISISTED,
    }
    let mut states = vec![State::UNVISISTED; num_courses as usize];

    fn dfs(node: usize, states: &mut Vec<State>, graph: &HashMap<i32, Vec<i32>>) -> bool {
        let state = states[node];
        match state {
            State::VISITED => true,
            State::VISITING => false,
            State::UNVISISTED => {
                states[node] = State::VISITING;
                if let Some(nigh) = graph.get(&(node as i32)) {
                    for &n in nigh {
                        if !dfs(n as usize, states, graph) {
                            return false;
                        }
                    }
                };
                states[node] = State::VISITED;
                true
            }
        }
    }

    for i in 0..num_courses {
        if !dfs(i as usize, states.as_mut(), &graph) {
            return false;
        }
    }
    true
}
// LeetCode #210
pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
    let mut res = vec![];
    let mut graph: HashMap<i32, Vec<i32>> = HashMap::new();
    for ed in prerequisites.iter() {
        graph
            .entry(ed[0])
            .and_modify(|e| e.push(ed[1]))
            .or_insert(vec![ed[1]]);
    }
    #[derive(Debug, Clone, Copy)]
    enum State {
        VISITING,
        VISITED,
        UNVISISTED,
    }
    let mut states = vec![State::UNVISISTED; num_courses as usize];

    fn dfs(
        node: usize,
        states: &mut Vec<State>,
        graph: &HashMap<i32, Vec<i32>>,
        order: &mut Vec<i32>,
    ) -> bool {
        let state = states[node];
        match state {
            State::VISITED => true,
            State::VISITING => false,
            State::UNVISISTED => {
                states[node] = State::VISITING;
                if let Some(nigh) = graph.get(&(node as i32)) {
                    for &n in nigh {
                        if !dfs(n as usize, states, graph, order) {
                            return false;
                        }
                    }
                };
                states[node] = State::VISITED;
                order.push(node as i32);
                true
            }
        }
    }

    for i in 0..num_courses {
        if !dfs(i as usize, states.as_mut(), &graph, &mut res) {
            return vec![];
        }
    }
    res
}
// LeetCode #417
pub fn pacific_atlantic(heights: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let (m, n) = (heights.len(), heights[0].len());
    let mut res = vec![];

    let mut p_que = VecDeque::new();
    let mut p_seen = HashSet::new();
    let mut a_que = VecDeque::new();
    let mut a_seen = HashSet::new();

    for j in 0..n {
        p_que.push_back((0, j));
        p_seen.insert((0, j));
    }
    for i in 1..m {
        p_que.push_back((i, 0));
        p_seen.insert((i, 0));
    }
    for j in 0..n - 1 {
        a_que.push_back((m - 1, j));
        a_seen.insert((m - 1, j));
    }
    for i in 0..m {
        a_que.push_back((i, n - 1));
        a_seen.insert((i, n - 1));
    }

    fn bfs(
        que: &mut VecDeque<(usize, usize)>,
        seen: &mut HashSet<(usize, usize)>,
        grid: &Vec<Vec<i32>>,
        m: i32,
        n: i32,
    ) {
        while !que.is_empty() {
            let (i, j) = que.pop_front().unwrap();

            for (i_off, j_off) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
                let (r, c) = (i as i32 + i_off, j as i32 + j_off);
                if 0 <= r
                    && r < m
                    && 0 <= c
                    && c < n
                    && grid[r as usize][c as usize] >= grid[i][j]
                    && !seen.contains(&(r as usize, c as usize))
                {
                    seen.insert((r as usize, c as usize));
                    que.push_back((r as usize, c as usize));
                }
            }
        }
    }
    bfs(&mut a_que, &mut a_seen, &heights, m as i32, n as i32);
    bfs(&mut p_que, &mut p_seen, &heights, m as i32, n as i32);

    for (p, q) in a_seen.intersection(&p_seen) {
        res.push(vec![*p as i32, *q as i32]);
    }

    res
}
// LeetCode #994
pub fn oranges_rotting(mut grid: Vec<Vec<i32>>) -> i32 {
    let (m, n) = (grid.len(), grid[0].len());
    let mut que = VecDeque::new();
    let mut fresh_num = 0;

    for i in 0..m {
        for j in 0..n {
            if grid[i][j] == 2 {
                que.push_back((i, j));
            } else if grid[i][j] == 1 {
                fresh_num += 1;
            }
        }
    }
    if fresh_num == 0 {
        return 0;
    }
    let mut min = -1;
    while !que.is_empty() {
        let q_s = que.len();
        min += 1;
        for _ in 0..q_s {
            let (i, j) = que.pop_front().unwrap();
            for (r, c) in [(i, j + 1), (i + 1, j), (i - 1, j), (i, j - 1)] {
                if 0 <= r && r < m && 0 <= c && c < n && grid[r][c] == 1 {
                    grid[r][c] = 2;
                    fresh_num -= 1;
                    que.push_back((r, c));
                }
            }
        }
    }
    if fresh_num == 0 {
        min
    } else {
        -1
    }
}
// LeetCode #3286
pub fn find_safe_walk(grid: Vec<Vec<i32>>, health: i32) -> bool {
    let (m, n) = (grid.len(), grid[0].len());
    let mut que = VecDeque::new();
    let mut min_dist = vec![vec![i32::MAX; n]; m];

    min_dist[0][0] = grid[0][0];
    que.push_back((grid[0][0], 0i32, 0i32));
    while let Some((d, i, j)) = que.pop_front() {
        if i == (m - 1) as i32 && j == (n - 1) as i32 && health - min_dist[m - 1][n - 1] > 0 {
            return true;
        }
        for (i_off, j_off) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
            let (r, c) = (i + i_off, j + j_off);
            if 0 <= r && r < m as i32 && 0 <= c && c < n as i32 {
                let val = grid[r as usize][c as usize];
                if min_dist[i as usize][j as usize] + val < min_dist[r as usize][c as usize] {
                    min_dist[r as usize][c as usize] = min_dist[i as usize][j as usize] + val;
                    match grid[r as usize][c as usize] {
                        0 => {
                            que.push_front((val, r, c));
                        }
                        1 => {
                            que.push_back((val, r, c));
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    false
}
// LeetCode #2685
pub fn count_complete_components(n: i32, edges: Vec<Vec<i32>>) -> i32 {
    let mut adj_list: Vec<Vec<i32>> = vec![vec![]; n as usize];
    for i in &edges {
        adj_list[i[0] as usize].push(i[1]);
        adj_list[i[1] as usize].push(i[0]);
    }
    let size = n as usize;
    let mut seen = vec![false; size as usize];
    let mut ans = 0;

    fn dfs(n: i32, nodes: &mut Vec<i32>, seen: &mut Vec<bool>, adj_list: &Vec<Vec<i32>>) {
        if seen[n as usize] {
            return;
        }
        seen[n as usize] = true;
        nodes.push(n);
        for &nei in adj_list[n as usize].iter() {
            dfs(nei, nodes, seen, adj_list);
        }
    }

    for n in 0..n {
        if seen[n as usize] {
            continue;
        }
        let mut comp = vec![];
        dfs(n, &mut comp, &mut seen, &adj_list);
        let mut flag = true;
        for v in comp.iter() {
            if comp.len() - 1 != adj_list[*v as usize].len() {
                flag = false;
                break;
            }
        }
        if flag {
            ans += 1;
        }
    }
    ans
}

//LeetCode #3310
pub fn remaining_methods(n: i32, k: i32, invocations: Vec<Vec<i32>>) -> Vec<i32> {
    let mut invok = vec![vec![]; n as usize]; // ai -> [bi]
    for e in &invocations {
        invok[e[0] as usize].push(e[1]);
    }

    use std::collections::HashSet;
    let mut suspicious: HashSet<i32> = HashSet::new();
    let mut stack = vec![k];
    while let Some(m) = stack.pop() {
        if !suspicious.insert(m) {
            continue;
        }
        for &nx in &invok[m as usize] {
            stack.push(nx);
        }
    }

    for e in &invocations {
        if suspicious.contains(&e[1]) && !suspicious.contains(&e[0]) {
            return (0..n).collect(); // cannot remove -> remove none
        }
    }

    (0..n).filter(|m| !suspicious.contains(m)).collect()
}

//LeetCode 1254
pub fn closed_island(grid: Vec<Vec<i32>>) -> i32 {
    let (m, n) = (grid.len(), grid[0].len());
    if m <= 2 || n <= 2 {
        return 0;
    }
    let mut states = vec![vec![false; n]; m];

    const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    let mut closed_island_count = 0;

    for r in 1..m - 1 {
        for c in 1..n - 1 {
            if grid[r][c] == 0 && !states[r][c] {
                let mut is_closed = true;
                use std::collections::VecDeque;
                let mut que = VecDeque::new();

                states[r][c] = true;
                que.push_back((r, c));

                while let Some((c_r, c_c)) = que.pop_front() {
                    if c_r == 0 || c_c == 0 || c_c == n - 1 || c_r == m - 1 {
                        is_closed = false;
                    }

                    for (dr, dc) in DIRS {
                        let nr = dr + c_r as i32;
                        let nc = dc + c_c as i32;

                        if nr >= 0 && nr < m as i32 && nc >= 0 && nc < n as i32 {
                            let nr = nr as usize;
                            let nc = nc as usize;

                            if !states[nr][nc] && grid[nr][nc] == 0 {
                                states[nr][nc] = true;
                                que.push_back((nr, nc));
                            }
                        }
                    }
                }

                if is_closed {
                    closed_island_count += 1;
                }
            }
        }
    }

    closed_island_count
}

//LeetCode 3619
pub fn count_islands(grid: Vec<Vec<i32>>, k: i32) -> i32 {
    let (m, n) = (grid.len(), grid[0].len());
    let mut states = vec![vec![false; n]; m];

    const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    let mut closed_island_count = 0;

    for r in 0..m {
        for c in 0..n {
            if grid[r][c] != 0 && !states[r][c] {
                let mut total_val = grid[r][c] as i64;
                use std::collections::VecDeque;
                let mut que = VecDeque::new();

                states[r][c] = true;
                que.push_back((r, c));

                while let Some((c_r, c_c)) = que.pop_front() {
                    for (dr, dc) in DIRS {
                        let nr = dr + c_r as i32;
                        let nc = dc + c_c as i32;

                        if nr >= 0 && nr < m as i32 && nc >= 0 && nc < n as i32 {
                            let nr = nr as usize;
                            let nc = nc as usize;

                            if !states[nr][nc] && grid[nr][nc] != 0 {
                                total_val += grid[nr][nc] as i64;
                                states[nr][nc] = true;
                                que.push_back((nr, nc));
                            }
                        }
                    }
                }

                if total_val % k as i64 == 0 {
                    closed_island_count += 1;
                }
            }
        }
    }

    closed_island_count
}

//LeetCode 3963
pub fn create_grid(m: i32, n: i32) -> Vec<String> {
    let (m, n) = (m as usize, n as usize);
    let mut ans = Vec::new();
    for _ in 0..m - 1 {
        ans.push(format!(".{}", "#".repeat(n - 1)));
    }
    ans.push(format!("{}", ".".repeat(n)));
    ans
}

//LeetCode 1992
pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let (m, n) = (land.len(), land[0].len());
    let mut states = vec![vec![false; n]; m];
    let mut res = Vec::new();

    for r in 0..m {
        for c in 0..n {
            if land[r][c] != 0 && !states[r][c] {
                let mut crr_farm = Vec::new();
                crr_farm.push(r);
                crr_farm.push(c);

                let (mut i, mut j) = (r, c);
                while i + 1 < m {
                    if land[i + 1][j] == 1 {
                        i += 1;
                    } else {
                        break;
                    }
                }
                while j + 1 < n {
                    if land[i][j + 1] == 1 {
                        j += 1;
                    } else {
                        break;
                    }
                }
                crr_farm.push(i);
                crr_farm.push(j);
                for p in r..=i {
                    for q in c..=j {
                        states[p][q] = true;
                    }
                }
                res.push(crr_farm.iter().map(|&x| x as i32).collect());
            }
        }
    }
    res
}
