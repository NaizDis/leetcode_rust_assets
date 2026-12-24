use core::num;
use std::{
    cell::RefCell,
    cmp::{self, Ordering},
    collections::HashMap,
    i32::MIN,
    rc::Rc,
    usize,
};
// LeetCode #1768
pub fn merge_alternately(word1: String, word2: String) -> String {
    word1
        .chars()
        .zip(word2.chars())
        .flat_map(|(c1, c2)| [c1, c2])
        .chain(word1.chars().skip(word2.len()))
        .chain(word2.chars().skip(word1.len()))
        .collect()
}

// LeetCode #13
pub fn roman_to_int(s: String) -> i32 {
    let mut res = 0;
    let chars: Vec<char> = s.chars().collect();
    let hash = HashMap::from([
        ('I', 1),
        ('V', 5),
        ('X', 10),
        ('L', 50),
        ('C', 100),
        ('D', 500),
        ('M', 1000),
    ]);

    for i in 0..chars.len() - 1 {
        if hash[&chars[i]] < hash[&chars[i + 1]] {
            res -= hash[&chars[i]];
        } else {
            res += hash[&chars[i]];
        }
    }
    res += hash[&chars[chars.len() - 1]];
    res
}

// LeetCode #392
pub fn is_subsequence(s: String, t: String) -> bool {
    let s_chars: Vec<char> = s.chars().collect();
    let t_chars: Vec<char> = t.chars().collect();
    let (mut i, mut j) = (0, 0); // Pointers for s and t

    while i < s_chars.len() && j < t_chars.len() {
        if s_chars[i] == t_chars[j] {
            i += 1; // Move s pointer if characters match
        }
        j += 1; // Always move t pointer
    }

    i == s_chars.len() // If i reached the end of s, it's a subsequence
}

// LeetCode #121
pub fn max_profit(prices: Vec<i32>) -> i32 {
    let mut bday = prices[0];
    let mut profit: i32 = 0;
    for &i in prices.iter().skip(1) {
        if i < bday {
            bday = i;
        } else {
            let pot = i - bday;
            if pot > profit {
                profit = pot;
            }
        }
    }
    profit
}

// LeetCode #14
pub fn longest_common_prefix(strs: Vec<String>) -> String {
    let mut min_len: usize = usize::MAX;
    for i in &strs {
        if i.len() < min_len {
            min_len = i.len();
        }
    }
    let mut p = 0;
    'pp: while p < min_len {
        for j in &strs {
            if j.chars().nth(p) != strs[0].chars().nth(p) {
                break 'pp;
            }
        }
        p += 1;
    }
    strs[0][..p].to_string()
}
// LeetCode #228
pub fn summary_ranges(nums: Vec<i32>) -> Vec<String> {
    let mut res: Vec<String> = Vec::new();
    let mut i = 0;
    while i < nums.len() {
        let start = nums[i];
        while i < nums.len() - 1 && nums[i] + 1 == nums[i + 1] {
            i += 1;
        }
        if nums[i] == start {
            res.push(format!("{}", start));
        } else {
            res.push(format!("{}->{}", start, nums[i]));
        }
        i += 1;
    }
    res
}

// LeetCode #238
pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
    let mut l_mult: i32 = 1;
    let mut r_mult: i32 = 1;
    let n = nums.len();
    let mut l_arr = Vec::new();
    let mut r_arr = Vec::new();

    for i in 0..n {
        let j = n - 1 - i;
        l_arr.push(l_mult);
        r_arr.push(r_mult);
        l_mult *= nums[i];
        r_mult *= nums[j];
    }
    r_arr.reverse();

    l_arr.iter().zip(&r_arr).map(|(a, b)| a * b).collect()
}

// LeetCode #56
pub fn merge(mut intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    intervals.sort_by(|q, r| q[0].cmp(&r[0]));
    let mut res: Vec<Vec<i32>> = Vec::new();

    for interval in intervals {
        let prev = match res.last_mut() {
            Some(a) => a,
            None => {
                res.push(interval);
                continue;
            }
        };

        if prev[1] >= interval[0] {
            *prev = vec![prev[0], std::cmp::max(prev[1], interval[1])];
        } else {
            res.push(interval);
        }
    }
    res
}

// LeetCode #2239
pub fn find_closest_number(nums: Vec<i32>) -> i32 {
    use std::cmp::Ordering;
    nums.into_iter()
        .max_by(|x, y| match y.abs().cmp(&(x.abs())) {
            Ordering::Equal => x.cmp(y),
            abs_cmp => abs_cmp,
        })
        .unwrap()
}

// LeetCode #54
pub fn spiral_order(matrix: Vec<Vec<i32>>) -> Vec<i32> {
    if matrix.is_empty() || matrix[0].is_empty() {
        return vec![];
    }

    let mut res = Vec::new();
    let rows = matrix.len();
    let cols = matrix[0].len();

    let mut top = 0;
    let mut bottom = rows as i32 - 1;
    let mut left = 0;
    let mut right = cols as i32 - 1;

    while top <= bottom && left <= right {
        // Traverse right
        for c in left..=right {
            res.push(matrix[top as usize][c as usize]);
        }
        top += 1;

        // Traverse down
        for r in top..=bottom {
            res.push(matrix[r as usize][right as usize]);
        }
        right -= 1;

        // Traverse left, if there are still rows to traverse
        if top <= bottom {
            for c in (left..=right).rev() {
                res.push(matrix[bottom as usize][c as usize]);
            }
            bottom -= 1;
        }

        // Traverse up, if there are still columns to traverse
        if left <= right {
            for r in (top..=bottom).rev() {
                res.push(matrix[r as usize][left as usize]);
            }
            left += 1;
        }
    }
    res
}

// LeetCode #48
pub fn rotate(matrix: &mut Vec<Vec<i32>>) {
    let dim = matrix.len();
    for i in 0..dim {
        for j in i + 1..dim {
            let temp = matrix[i][j];
            matrix[i][j] = matrix[j][i];
            matrix[j][i] = temp;
        }
    }
    for i in matrix {
        i.reverse();
    }
}
// LeetCode #1027
pub fn larg_arith_sub(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    if n <= 2 {
        return n as i32; // An array of 0, 1, or 2 elements is trivially an arithmetic subarray
    }

    let mut max_len = 2;
    let mut current_len = 2;
    // Iterate from the third element to check for arithmetic progression
    for i in 2..n {
        if nums[i] - nums[i - 1] == nums[i - 1] - nums[i - 2] {
            current_len += 1;
        } else {
            current_len = 2; // Reset if the progression breaks
        }
        max_len = cmp::max(max_len, current_len);
    }
    max_len
}
// LeetCode #53
pub fn max_sub_array(nums: Vec<i32>) -> i32 {
    let mut max: i32 = MIN;
    let mut sum = 0;
    for i in nums {
        sum += i;
        max = max.max(sum);
        if sum < 0 {
            sum = 0;
        }
    }
    max
}
// LeetCode #509
pub fn fib(n: i32) -> i32 {
    let mut arr = vec![0, 1];
    for i in 2..=n as usize {
        arr.push(arr[i - 1] + arr[i - 2]);
    }
    arr[n as usize]
}
// LeetCode#
pub fn master_magic_dcode(n: i32, x: i32, y: i32, diff: Vec<i32>) -> i32 {
    let mut res = 0;
    for i in diff {
        match (i * x).cmp(&y) {
            Ordering::Greater | Ordering::Equal => res += y,
            Ordering::Less => res += i * x,
        }
    }
    res
}
// LeetCode#
pub fn rnd_file_dcode(nums: Vec<i32>) -> (i32, i32) {
    let mut nums: Vec<i32> = nums.clone();
    nums.sort_by(|a, b| b.abs().cmp(&a.abs()));
    let (mut a, mut b) = (0, 0);
    let mut turn = true;
    for i in nums {
        match turn {
            true => {
                if i > 0 {
                    a += i;
                } else {
                    b += i;
                }
            }
            false => {
                if i > 0 {
                    b += i;
                } else {
                    a += i;
                }
            }
        }
        turn = !turn;
    }
    (a, b)
}
// LeetCode#
pub fn chosen_one_dcode(strr: String) -> char {
    let mut map = HashMap::new();
    for i in strr.chars() {
        map.entry(i).and_modify(|e| *e += 1).or_insert(1);
    }
    *map.iter()
        .max_by(|a, b| a.1.cmp(&b.1))
        .map(|(x, _v)| x)
        .unwrap()
}
// LeetCode#
pub fn paint_wall_dcode(strr: String) -> bool {
    let chrs: Vec<char> = strr.chars().collect();
    let n = strr.len();
    let (mut l, mut r) = (0, n - 1);
    let mut temp = vec!['0'; n];

    // Loop until pointers meet or cross, ensuring all characters are considered
    while l <= r {
        let mut found_one_at_l = false;
        let mut found_one_at_r = false;

        // Find the first '1' from the left, or reach r
        while l <= r && chrs[l] == '0' {
            // If we find a '0', the corresponding right side must also be a '0'
            // for symmetry, if we haven't processed it yet
            if temp[n - 1 - l] != '0' {
                // Check if the symmetric position was '1' already
                return false; // Asymmetry found
            }
            l += 1;
        }
        if l <= r && chrs[l] == '1' {
            found_one_at_l = true;
        }

        // Find the first '1' from the right, or reach l
        while l <= r && chrs[r] == '0' {
            // If we find a '0', the corresponding left side must also be a '0'
            // for symmetry, if we haven't processed it yet
            if temp[n - 1 - r] != '0' {
                // Check if the symmetric position was '1' already
                return false; // Asymmetry found
            }
            r -= 1;
        }
        if l <= r && chrs[r] == '1' {
            found_one_at_r = true;
        }

        // If '1's were found symmetrically, mark them in temp
        if found_one_at_l && found_one_at_r && l <= r {
            temp[l] = '1';
            temp[r] = '1';
            l += 1;
            r -= 1;
        } else if found_one_at_l || found_one_at_r {
            // If only one side found a '1' (or l == r and only one '1' found in middle)
            // This indicates asymmetry unless it's the very middle for an odd length string
            if l == r && found_one_at_l && !found_one_at_r {
                // Middle element '1'
                temp[l] = '1';
                l += 1;
                r -= 1;
            } else {
                return false; // Asymmetry (e.g., '10', '01')
            }
        }
    }

    // After processing, the original string must exactly match the constructed 'temp'
    // This ensures all '0's were handled correctly and only symmetric '1's were "painted".
    chrs == temp
}

// LeetCode#
pub fn death_note_dcode(l: i32, r: i32) -> bool {
    let smll = l.min(r);
    let big = l.max(r);
    (l + r) % 3 == 0 && smll >= big / 2
}

// LeetCode #118
pub fn pascal_tri(rowId: u32, _row: Vec<u32>) -> Vec<u32> {
    // _row is ignored as we calculate the row from scratch
    if rowId == 0 {
        return vec![1];
    }

    let mut prev_row = vec![1]; // Start with row 0

    for _k in 1..=rowId {
        // Iterate from row 1 up to rowId
        let mut next_row = vec![1]; // Each row starts with 1
        for i in 0..prev_row.len() - 1 {
            next_row.push(prev_row[i] + prev_row[i + 1]);
        }
        next_row.push(1); // Each row ends with 1
        prev_row = next_row;
    }
    prev_row // Return the calculated rowId-th row
}

struct Node {
    key: i32,
    value: i32,
    next: Option<Nodevalue>,
    prev: Option<Nodevalue>,
}
type Nodevalue = Rc<RefCell<Node>>;

#[derive(Default)]
// LeetCode #146
struct LRUCache {
    hash: HashMap<i32, Nodevalue>,
    cap: usize,
    head: Option<Nodevalue>,
    tail: Option<Nodevalue>,
}

// LeetCode #3637
pub fn is_trionic(nums: Vec<i32>) -> bool {
    let n = nums.len();
    let (mut p, mut q) = (0, n - 1);
    if n <= 3 {
        return false;
    }
    loop {
        if nums[p] < nums[p + 1] && p < n - 1 {
            break;
        };
        p = p + 1;
    }
    loop {
        if nums[q] > nums[q - 1] && q > 0 {
            break;
        };
        q = q - 1;
    }
    p < q
}
// LeetCode #5
pub fn longest_palindrome(s: String) -> String {
    let s_b = s.as_bytes();
    let n = s.len() as i32;
    let mut left = 0i32;
    let mut right = 0i32;
    let mut lonstr = "";
    let mut len_lon = 0;

    for i in 0..n {
        //odd len string
        right = i;
        left = i;
        while left >= 0 && right < n && s_b[left as usize] == s_b[right as usize] {
            if right - left + 1 > len_lon {
                len_lon = right - left + 1;
                lonstr = &s[left as usize..(right + 1) as usize];
            }
            left -= 1;
            right += 1;
        }

        //even len string
        right = i + 1;
        left = i;
        while left >= 0 && right < n && s_b[left as usize] == s_b[right as usize] {
            if right - left + 1 > len_lon {
                len_lon = right - left + 1;
                lonstr = &s[left as usize..(right + 1) as usize];
            }
            left -= 1;
            right += 1;
        }
    }
    String::from(lonstr)
}

// LeetCode #647
pub fn countpalindrom(s: String) -> i32 {
    let mut hash = [0; 26];
    for i in s.bytes() {
        hash[(i - b'a') as usize] += 1;
    }

    let (mut dp0, mut dp1) = (1, 0);

    for i in hash {
        let (odd, even);
        if i == 0 {
            even = 1;
            odd = 0;
        } else {
            even = 1 << (i - 1);
            odd = 1 << (i - 1);
        }
        let new0 = dp0 * even;
        let new1 = dp1 * even + dp0 * odd;
        dp0 = new0;
        dp1 = new1;
    }
    dp0 + dp1
}
// LeetCode #1288
pub fn remove_covered_intervals(mut intervals: Vec<Vec<i32>>) -> i32 {
    // O(n^2)
    // let mut ans = vec![];
    // let n = intervals.len();
    // for i in 0..n {
    //     let mut flag = true;
    //     for j in 0..n {
    //         if i == j {
    //             continue;
    //         }
    //         if intervals[j][0] <= intervals[i][0] && intervals[j][1] >= intervals[i][1] {
    //             flag = false;
    //         }
    //     }
    //     if flag {
    //         ans.push(&intervals[i]);
    //     }
    //     flag = true;
    // }
    // ans.len() as _
    //
    //O(nlogn)
    //
    //
    intervals.sort_by(|a, b| a[0].cmp(&b[0]).then(b[1].cmp(&a[1])));
    let mut count = 1;
    let mut prev = &intervals[0];
    for crr in &intervals[1..] {
        if crr[1] > prev[1] {
            count += 1;
            prev = crr;
        }
    }
    count
}
// LeetCode#
pub fn seconds_between_times(start_time: String, end_time: String) -> i32 {
    let secs = |s: &str| -> i32 {
        let parts: Vec<i32> = s.split(':').map(|n| n.parse().unwrap()).collect();
        parts[0] * 3600 + parts[1] * 60 + parts[2]
    };
    let start = secs(&start_time);
    let end = secs(&end_time);
    (end - start).rem_euclid(86400)
}
// LeetCode #9
pub fn is_palindrome(x: i32) -> bool {
    let num: Vec<i32> = x.to_string().bytes().map(|b| (b - b'0') as i32).collect();
    let (mut l, mut r) = (0, num.len() - 1);
    let mut flag = true;
    while r > l {
        if num[l] == num[r] {
            l += 1;
            r -= 1;
        } else {
            flag = false;
            break;
        }
    }
    flag
}

//LeetCode #1260
pub fn shift_grid(grid: Vec<Vec<i32>>, k: i32) -> Vec<Vec<i32>> {
    let (m, n) = (grid.len(), grid[0].len());
    let mut flat = grid.concat();
    let cl = flat.len() as i32;
    flat.rotate_right((k % cl) as usize);
    let tt = flat.chunks(n).map(|v| v.to_vec()).collect();
    tt
}

// LeetCode #3499
pub fn max_active_sections_after_trade1(s: String) -> i32 {
    let s = s.as_bytes();
    let n = s.len();
    let mut i = 0;
    let mut blocks = vec![];

    while i < n {
        let curr = s[i];
        let mut j = i;
        while j < n && s[j] == curr {
            j += 1;
        }
        blocks.push((curr == b'1', (j - i) as i32));
        i = j
    }

    let total_one = blocks
        .iter()
        .filter(|(is_one, _)| *is_one)
        .map(|(_, sz)| sz)
        .sum();

    if blocks.len() < 3 {
        return total_one;
    }

    let mut max_gain = 0;
    for i in 1..blocks.len() - 1 {
        if blocks[i].0 && !blocks[i - 1].0 && !blocks[i + 1].0 {
            max_gain = max_gain.max(blocks[i - 1].1 + blocks[i + 1].1);
        }
    }
    total_one + max_gain
}
pub fn max_alternating_sum(mut nums: Vec<i32>) -> i64 {
    nums.iter().map(|&a| a.abs());
    nums.sort_by_key(|&a| (a as i64) * (a as i64));
    let n = nums.len();
    let mut sum: i64 = 0;
    for i in 0..n / 2 {
        sum -= (nums[i] as i64) * (nums[i] as i64);
    }
    for i in n / 2..n {
        sum += (nums[i] as i64) * (nums[i] as i64);
    }
    sum
}
//LeetCode 2089
pub fn target_indices(mut nums: Vec<i32>, target: i32) -> Vec<i32> {
    let mut ans = Vec::new();
    nums.sort_unstable();
    for i in 0..nums.len() {
        if nums[i] == target {
            ans.push(i as i32);
        }
    }
    ans
}

//LeetCode 4
pub fn find_median_sorted_arrays(nums1: Vec<i32>, nums2: Vec<i32>) -> f64 {
    let (a, b) = if nums1.len() > nums2.len() {
        (nums2, nums1)
    } else {
        (nums1, nums2)
    };
    let (m, n) = (a.len(), b.len());
    let half = (m + n + 1) / 2;
    let (mut lo, mut hi) = (0, m);

    while lo <= hi {
        let px = (lo + hi) / 2;
        let py = half - px;

        let max_left_a = if px == 0 { i32::MIN } else { a[px - 1] };
        let min_right_a = if px == m { i32::MAX } else { a[px] };
        let max_left_b = if py == 0 { i32::MIN } else { b[py - 1] };
        let min_right_b = if py == n { i32::MAX } else { b[py] };

        if max_left_a <= min_right_b && max_left_b <= min_right_a {
            let max_left = max_left_a.max(max_left_b);
            if (m + n) % 2 == 1 {
                return max_left as f64;
            }
            let min_right = min_right_a.min(min_right_b);
            return (max_left as f64 + min_right as f64) / 2.0;
        } else if max_left_a > min_right_b {
            hi = px - 1;
        } else {
            lo = px + 1;
        }
    }
    0.0
}

//LeetCode 3644
pub fn sort_permutation(nums: Vec<i32>) -> i32 {
    if nums.is_sorted() {
        return 0;
    }
    let n = nums.len();
    let mut max_k = n;
    let mut pos_vec = Vec::new();
    for i in 0..n {
        if nums[i] != i as i32 {
            pos_vec.push(i);
        }
    }
    for &i in &pos_vec {
        max_k = max_k & i;
    }
    max_k as i32
}

//LeetCode 3863
pub fn min_operations(s: String) -> i32 {
    let s_bits = s.as_bytes();
    let n = s.len();
    let (mut mx, mut min) = (b'a', b'z');
    for &c in s_bits {
        mx = mx.max(c);
        min = min.min(c);
    }
    if s_bits.is_sorted() {
        return 0;
    }
    if n == 2 {
        return -1;
    }
    if s_bits[0] == min || s_bits[n - 1] == mx {
        return 1;
    }
    for i in 1..n - 1 {
        if s_bits[i] == min || s_bits[i] == mx {
            return 2;
        }
    }
    3
}

//Leetcode 1844
pub fn replace_digits(s: String) -> String {
    let s_bts = s.as_bytes();
    let on = s_bts.len();
    let mut n = s_bts.len();
    let mut ev_flag = true;
    if on % 2 != 0 {
        ev_flag = false;
        n -= 1;
    }

    let mut res = String::new();
    let mut i = 0;

    while i < n {
        res.push(s_bts[i] as char);
        res.push((s_bts[i] + s_bts[i + 1] - b'0') as char);
        i += 2;
    }
    if !ev_flag {
        res.push(s_bts[on - 1] as char);
    }
    res
    // string replaceDigits(string s) {
    //         int len = s.size();
    //         if (len%2!=0) len--;
    //         for (int i =1;i<len;i+=2){
    //             s[i] = s[i]+s[i-1] - '0';
    //         }
    //         return s;
    //     }
}

//Leetcode 3732
pub fn max_product(nums: Vec<i32>) -> i64 {
    let n = nums.len();
    let mut n_nums: Vec<i64> = nums.iter().map(|&x| x.abs() as i64).collect();
    n_nums.sort();
    100_000 * n_nums[n - 1] * n_nums[n - 2]
    // long long maxProduct(vector<int>& nums) {
    //     long long mx_1 = LLONG_MIN;
    //     long long mx_2 = LLONG_MIN;
    //     int n = nums.size();
    //     for (int i = 0;i<n;i++){
    //         int n = abs(nums[i]);
    //         if (n>mx_1){
    //             mx_2=mx_1;
    //             mx_1=n;
    //         }else if (n>mx_2){
    //             mx_2 = n;
    //         }
    //     }
    //     return 10e4 * mx_1 * mx_2;
    //
    // }
}

//Leetcode 2256
pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut sum_f = vec![0i64; n];
    sum_f[0] = nums[0] as i64;
    for i in 1..n {
        sum_f[i] = sum_f[i - 1] + nums[i] as i64;
    }
    let t = sum_f[n - 1];

    let mut min_val = i64::MAX;
    let mut min_idx = 0;

    for i in 0..n {
        let left_avg = sum_f[i] / (i as i64 + 1);
        let right_avg = if i == n - 1 {
            0
        } else {
            (t - sum_f[i]) / (n as i64 - i as i64 - 1)
        };
        let diff = (left_avg - right_avg).abs();
        if diff < min_val {
            min_val = diff;
            min_idx = i;
        }
    }
    min_idx as i32
}

//Leetcode 3872
pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
    let n = nums.len();

    let mut d = vec![f64::NAN; n + 1];
    for i in 1..n {
        d[i] = (nums[i] - nums[i - 1]) as f64;
    }

    let mut pre = vec![1usize; n + 1];
    let mut suf = vec![1usize; n + 1];

    for i in 1..n + 1 {
        if d[i] == d[i - 1] {
            pre[i] = pre[i - 1] + 1;
        }
    }
    for j in (0..n).rev() {
        if d[j] == d[j + 1] {
            suf[j] = suf[j + 1] + 1;
        }
    }

    let mut res = *suf.iter().max().unwrap() + 1;
    for i in 1..n - 1 {
        let s = d[i] + d[i + 1];
        let l = if 2.0 * d[i - 1] == s { pre[i - 1] } else { 0 };
        let r = if 2.0 * d[i + 2] == s { suf[i + 2] } else { 0 };
        res = res.max(l + r + 2);
    }
    (res.min(n - 1) + 1) as i32
}

//LeetCode 3545
pub fn min_deletion(s: String, k: i32) -> i32 {
    let s = s.as_bytes();
    let mut hash = vec![0; 26];
    for i in s {
        hash[(i - b'a') as usize] += 1;
    }
    hash.sort_unstable_by(|a, b| b.cmp(a));
    hash.iter().skip(k as usize).sum()
}
