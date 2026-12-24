use core::num;
use std::{intrinsics::fmul_fast, io::BufRead, vec};

// LeetCode #70
pub fn climb_stairs(n: i32) -> i32 {
    if n <= 2 {
        return n;
    }
    let mut a = 1;
    let mut b = 2;
    for _ in 2..n {
        let temp = b;
        b = a + b;
        a = temp;
    }
    b
}
// LeetCode #746
pub fn min_cost_climbing_stairs(cost: Vec<i32>) -> i32 {
    let n = cost.len();
    let mut min_cost = vec![0, 0];
    for i in 2..n + 1 {
        let next_cost = (min_cost[i - 2] + cost[i - 2]).min(min_cost[i - 1] + cost[i - 1]);
        min_cost.push(next_cost);
    }
    min_cost[n]
}
// LeetCode #198
pub fn rob(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    if n == 1 {
        return nums[0];
    }
    if n == 2 {
        return nums[0].max(nums[1]);
    }

    let mut res = vec![nums[0], nums[0].max(nums[1])];
    for i in 2..n {
        let crr = res[i - 1].max(nums[i] + res[i - 2]);
        res.push(crr);
    }
    *res.iter().last().unwrap()
}
// LeetCode #62
pub fn unique_paths(m: i32, n: i32) -> i32 {
    // Recursive Solution -- Time Limit Exceeded -- O(2^(m+n))
    // if m == 1 || n == 1 {
    //     return 1;
    // }
    // unique_paths(m - 1, n) + unique_paths(m, n - 1)
    //
    // Dynamic Programming -- O(m*n)
    let mut dp = vec![vec![0; n as usize]; m as usize];
    for i in 0..m as usize {
        dp[i][0] = 1;
    }
    for i in 0..n as usize {
        dp[0][i] = 1;
    }
    for i in 1..m as usize {
        for j in 1..n as usize {
            dp[i][j] = dp[i - 1][j] + dp[i][j - 1];
        }
    }
    dp[(m - 1) as usize][(n - 1) as usize]
}
// LeetCode #55
pub fn can_jump(nums: Vec<i32>) -> bool {
    //O(n) -- Greedy Approach
    let n = nums.len();
    // let mut max_reach = 0;
    // for i in 0..n {
    //     if i > max_reach {
    //         return false;
    //     }
    //     max_reach = max_reach.max(i + nums[i] as usize);
    // }
    // true
    //
    //End Greed Approach
    let mut goal = n - 1;

    for i in (0..n - 1).rev() {
        if i + nums[i] as usize >= goal {
            goal = i;
        }
    }

    goal == 0
}
// LeetCode #322
pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
    // Dynamic Programming -- O(n*amount)
    let mut dp = vec![amount + 1; amount as usize + 1];
    dp[0] = 0;
    for i in 1..=amount as usize {
        for coin in &coins {
            if i >= *coin as usize {
                dp[i] = dp[i].min(dp[i - *coin as usize] + 1);
            }
        }
    }
    if dp[amount as usize] > amount {
        -1
    } else {
        dp[amount as usize]
    }
}
// LeetCode #518
pub fn change(amount: i32, coins: Vec<i32>) -> i32 {
    let n = coins.len();
    let mut dp = vec![vec![0; amount as usize + 1]; n + 1];

    //base case
    //we cannot make amount 0 for any case
    for i in 0..=n {
        dp[i][0] = 1;
    }

    for i in 1..=n {
        for j in 1..=amount {
            let j = j as usize;
            if coins[i - 1] <= j as i32 {
                dp[i][j] = dp[i][j - (coins[i - 1] as usize)] + dp[i - 1][j];
            } else {
                dp[i][j] = dp[i - 1][j];
            }
        }
    }
    dp[n][amount as usize]
}
// LeetCode #3336
pub fn subsequence_pair_count(nums: Vec<i32>) -> i32 {
    const MOD: i64 = 1_000_000_007;

    fn gcd(mut a: i32, mut b: i32) -> i32 {
        while b != 0 {
            let temp = b;
            b = a % b;
            a = temp;
        }
        a
    }

    use std::collections::HashMap;
    let mut dp = HashMap::new();
    dp.insert((0i32, 0i32), 1i64);

    for &x in &nums {
        let prev: Vec<_> = dp.drain().collect();
        for ((g1, g2), cnt) in prev {
            // skip
            *dp.entry((g1, g2)).or_default() =
                (dp.get(&(g1, g2)).copied().unwrap_or(0) + cnt) % MOD;
            // put in seq1
            let ng1 = if g1 == 0 { x } else { gcd(g1, x) };
            *dp.entry((ng1, g2)).or_default() =
                (dp.get(&(ng1, g2)).copied().unwrap_or(0) + cnt) % MOD;
            // put in seq2
            let ng2 = if g2 == 0 { x } else { gcd(g2, x) };
            *dp.entry((g1, ng2)).or_default() =
                (dp.get(&(g1, ng2)).copied().unwrap_or(0) + cnt) % MOD;
        }
    }

    let mut ans: i64 = 0;
    for ((g1, g2), cnt) in &dp {
        if g1 == g2 && *g1 != 0 {
            ans = (ans + cnt) % MOD;
        }
    }
    ans as i32
}
//LeetCode #221
pub fn maximal_square(matrix: Vec<Vec<char>>) -> i32 {
    let (m, n) = (matrix.len(), matrix[0].len());
    let mut max_area = 0;
    let mut dp = vec![vec![0; n + 1]; m + 1];
    for i in 0..m {
        for j in 0..n {
            if matrix[i][j] == '1' {
                dp[i + 1][j + 1] =
                    std::cmp::min(dp[i][j], std::cmp::min(dp[i + 1][j], dp[i][j + 1])) + 1;
                max_area = std::cmp::max(max_area, dp[i + 1][j + 1]);
            }
        }
    }
    max_area * max_area
}

//LeetCode 3665
pub fn unique_paths2(grid: Vec<Vec<i32>>) -> i32 {
    const MOD: i32 = 1_000_000_007;
    let (m, n) = (grid.len(), grid[0].len());
    let mut dp = vec![vec![(0, 0); n]; m];
    dp[0][0].0 = 1;

    for i in 0..m {
        for j in 0..n {
            if i > 0 {
                if grid[i - 1][j] == 0 {
                    dp[i][j].0 = (dp[i - 1][j].0 + dp[i - 1][j].1) % MOD;
                } else {
                    dp[i][j].0 = dp[i - 1][j].1;
                }
            }
            if j > 0 {
                if grid[i][j - 1] == 0 {
                    dp[i][j].1 = (dp[i][j - 1].0 + dp[i][j - 1].1) % MOD;
                } else {
                    dp[i][j].1 = dp[i][j - 1].0;
                }
            }
        }
    }
    (dp[m - 1][n - 1].0 + dp[m - 1][n - 1].1) % MOD
}

//LeetCode 2088
pub fn count_pyramids(grid: Vec<Vec<i32>>) -> i32 {
    let (m, n) = (grid.len(), grid[0].len());
    let mut res = 0;

    // Normal pyramid: apex at top, grows downward
    let mut dp = vec![vec![0; n]; m];
    for i in 0..m {
        for j in 0..n {
            if grid[i][j] == 1 {
                dp[i][j] = 1;
            }
        }
    }
    for i in (0..m - 1).rev() {
        for j in 1..n - 1 {
            if grid[i][j] == 1 {
                dp[i][j] = dp[i + 1][j - 1].min(dp[i + 1][j]).min(dp[i + 1][j + 1]) + 1;
            }
        }
    }
    for i in 0..m {
        for j in 0..n {
            if dp[i][j] >= 2 {
                res += (dp[i][j] - 1) as i32;
            }
        }
    }

    // Inverse pyramid: apex at bottom, grows upward
    let mut dp_d = vec![vec![0; n]; m];
    for i in 0..m {
        for j in 0..n {
            if grid[i][j] == 1 {
                dp_d[i][j] = 1;
            }
        }
    }
    for i in 1..m {
        for j in 1..n - 1 {
            if grid[i][j] == 1 {
                dp_d[i][j] = dp_d[i - 1][j - 1]
                    .min(dp_d[i - 1][j])
                    .min(dp_d[i - 1][j + 1])
                    + 1;
            }
        }
    }
    for i in 0..m {
        for j in 0..n {
            if dp_d[i][j] >= 2 {
                res += (dp_d[i][j] - 1) as i32;
            }
        }
    }

    res
}

//LeetCode 2086
pub fn minimum_buckets(hamsters: String) -> i32 {
    let arr = hamsters.as_bytes();
    let n = arr.len();
    let mut bit_arr = vec![0; n];
    let mut res = 0;
    for i in 0..n {
        if arr[i] == b'H' {
            bit_arr[i] = 1;
        }
    }
    if n == 1 && bit_arr[0] == 1 {
        return -1;
    }

    for i in 0..n {
        if bit_arr[i] != 1 {
            continue;
        }
        // Already fed by a bucket on the left?
        if i > 0 && bit_arr[i - 1] == 2 {
            continue;
        }
        // Feed by placing bucket on the right
        if i + 1 < n && bit_arr[i + 1] == 0 {
            bit_arr[i + 1] = 2;
            res += 1;
        }
        // Feed by placing bucket on the left
        else if i > 0 && bit_arr[i - 1] == 0 {
            bit_arr[i - 1] = 2;
            res += 1;
        } else {
            return -1;
        }
    }

    res
}

//LeetCode 3738
pub fn longest_subarray(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    if n <= 2 {
        return n as i32;
    }
    let mut pre = vec![1; n];
    let mut suf = vec![1; n];
    for i in 1..n {
        if nums[i - 1] <= nums[i] {
            pre[i] = pre[i - 1] + 1;
        }
    }

    for i in (0..n - 1).rev() {
        if nums[i] <= nums[i + 1] {
            suf[i] = suf[i + 1] + 1;
        }
    }
    let imP = if let Some(&mP) = pre.iter().max() {
        mP
    } else {
        1
    };
    let imS = if let Some(&mS) = suf.iter().max() {
        mS
    } else {
        1
    };
    let mut res = imS.max(imP);

    for i in 1..n - 1 {
        if nums[i - 1] <= nums[i + 1] {
            res = res.max(pre[i - 1] + suf[i + 1] + 1);
        } else {
            res = res.max(pre[i].max(suf[i]) + 1);
        }
    }
    res
}

//LeetCode 2262
pub fn appeal_sum(s: String) -> i64 {
    //Brute Force
    // let s = s.as_bytes();
    // let n = s.len();
    // let mut res = 0i64;
    // for i in 0..n {
    //     for j in 0..26 {
    //         if let Some(k) = s[0..i + 1].iter().rposition(|&x| x == j + b'a') {
    //             res += (k + 1) as i64;
    //         }
    //     }
    // }
    // res

    let mut last_pos = [0i64; 26];
    let mut res = 0i64;
    let mut cur = 0i64;

    for (i, &b) in s.as_bytes().iter().enumerate() {
        let c = (b - b'a') as usize;
        let idx = (i + 1) as i64;

        cur += idx - last_pos[c];
        last_pos[c] = idx;

        res += cur;
    }
    res
}

//LeetCode 1202
pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
    let n = s.len();
    let mut adj = vec![Vec::new(); n];
    for p in &pairs {
        let (a, b) = (p[0] as usize, p[1] as usize);
        adj[a].push(b);
        adj[b].push(a);
    }

    let mut bytes = s.into_bytes();
    let mut visited = vec![false; n];

    for start in 0..n {
        if visited[start] {
            continue;
        }

        let mut comp = Vec::new();
        let mut stack = vec![start];
        visited[start] = true;
        while let Some(u) = stack.pop() {
            comp.push(u);
            for &v in &adj[u] {
                if !visited[v] {
                    visited[v] = true;
                    stack.push(v);
                }
            }
        }
        comp.sort_unstable();
        let mut chars: Vec<u8> = comp.iter().map(|&i| bytes[i]).collect();
        chars.sort_unstable();
        for (&i, &c) in comp.iter().zip(chars.iter()) {
            bytes[i] = c;
        }
    }
    String::from_utf8(bytes).unwrap()
}
