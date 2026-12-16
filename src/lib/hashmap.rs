use core::num;
use std::{
    collections::{HashMap, HashSet},
    str::pattern::Pattern,
    usize,
};
// LeetCode #771
pub fn num_jewels_in_stones(jewels: String, stones: String) -> i32 {
    let mut map = HashMap::new();
    for i in stones.chars() {
        let count = map.entry(i).or_insert(0);
        *count += 1;
    }
    let mut res = 0;
    for (c, i) in map {
        if jewels.chars().any(|i| i == c) {
            res += i;
        }
    }
    res
}
// LeetCode #217
pub fn contains_duplicate(nums: Vec<i32>) -> bool {
    let mut map = HashMap::new();
    for i in nums {
        map.entry(i).and_modify(|e| *e += 1).or_insert(1);
    }
    map.values().any(|&b| b > 1)
}
// LeetCode #383
pub fn can_construct(ransom_note: String, magazine: String) -> bool {
    let mut map = HashMap::new();
    for i in magazine.chars() {
        map.entry(i).and_modify(|e| *e += 1).or_insert(1);
    }
    for i in ransom_note.chars() {
        map.entry(i).and_modify(|e| *e -= 1).or_insert(-1);
    }
    !map.values().any(|&b| b < 0)
}
// LeetCode #242
pub fn is_anagram(s: String, t: String) -> bool {
    let mut s_map = [0u32; 26];
    for i in s.as_bytes() {
        s_map[(i - b'a') as usize] += 1;
    }
    for i in t.as_bytes() {
        s_map[(i - b'a') as usize] -= 1;
    }
    !s_map.iter().any(|&i| i != 0)
}
// LeetCode #1189
pub fn max_number_of_balloons(text: String) -> i32 {
    let mut res = 0;
    let mut s_map = [0u32; 26];
    let ball = "balloon".as_bytes();
    for i in text.as_bytes() {
        s_map[(i - b'a') as usize] += 1;
    }
    'pp: loop {
        for i in ball {
            if s_map[(i - b'a') as usize] == 0 {
                break 'pp;
            } else {
                s_map[(i - b'a') as usize] -= 1;
            }
        }
        res += 1;
    }
    res
}
// LeetCode #1
pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let mut res: Vec<i32> = vec![];
    let mut map: HashMap<i32, i32> = HashMap::new();
    for (i, v) in nums.iter().enumerate() {
        match map.get(&(target - *v)) {
            Some(&i2) => return vec![i as i32, i2],
            None => map.insert(*v, i as i32),
        };
    }
    vec![]
}
// LeetCode #49
pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
    let mut map = HashMap::new();
    for i in strs {
        let mut key: Vec<char> = i.chars().collect();
        key.sort();
        map.entry(key).or_insert(vec![]).push(i);
    }
    map.values().cloned().collect()
}
// LeetCode #169
pub fn majority_element(nums: Vec<i32>) -> i32 {
    let (mut m, mut c) = (0, 0);
    for i in nums {
        if c == 0 {
            m = i;
            c = 1;
        } else if i == m {
            c += 1;
        } else {
            c -= 1;
        }
    }
    m
}
// LeetCode #128
pub fn longest_consecutive(mut nums: Vec<i32>) -> i32 {
    if nums.len() == 0 {
        return 0;
    }
    nums.sort();
    nums.dedup();
    let mut prev = nums[0];
    let mut max = 1;
    let mut count = 1;
    for i in nums {
        if i == prev + 1 {
            count += 1;
        } else {
            count = 1;
        }
        prev = i;
        max = std::cmp::max(max, count);
    }
    max = std::cmp::max(max, count);
    max
}
//Simpler Use take_while And Count
// LeetCode #128
pub fn longest_consecutive2(nums: Vec<i32>) -> i32 {
    let num_set: HashSet<_> = nums.iter().copied().collect();
    let mut map: HashMap<i32, i32> = HashMap::new();
    let mut ans = 0;
    for &num in &num_set {
        if !num_set.contains(&(num - 1)) {
            let count = (num..).take_while(|x| num_set.contains(x)).count();
            ans = ans.max(count);
        }
    }
    ans as i32
}
// LeetCode #2501
pub fn maximum_length(nums: Vec<i32>) -> i32 {
    let nums = nums.iter().map(|&x| x as i64).collect::<Vec<_>>();
    let mut map = HashMap::new();
    let mut ans = 1;
    for i in &nums {
        map.entry(i).and_modify(|e| *e += 1).or_insert(1);
    }
    for (&n, c) in map.clone().into_iter() {
        if n == 1 {
            ans = ans.max(c - (c % 2 == 0) as i64);
        } else if c > 1 {
            let mut n_ans = 1;
            let mut n = n * n;
            while let Some(&c) = map.get(&n) {
                n_ans += 2;
                if c == 1 {
                    break;
                }
                n *= n;
            }
            ans = ans.max(n_ans);
        }
    }
    ans as _
}

// LeetCode #1358
pub fn number_of_substrings(s: String) -> i32 {
    // let s_b = s.as_bytes();
    // let mut ans = 0;
    // let mut w_hash = [0;128];
    // let mut start = 0;
    //
    // for end in 0..s_b.len(){
    //     let cc = s_b[end];
    //     w_hash[cc as usize]+=1;
    //
    //     while w_hash[b'a' as usize]>0 && w_hash[b'b' as usize]>0 && w_hash[b'c' as usize]>0 {
    //         ans+=s_b.len()-end;
    //         w_hash[s_b[start] as usize]-=1;
    //         start+=1;
    //     }
    //
    // }
    // ans as _

    let mut ans = 0;
    let mut left = 0;
    let mut s_hash = [0; 3];
    let s_b = s.as_bytes();
    let n = s_b.len();

    for right in 0..n {
        s_hash[(s_b[right] - b'a') as usize] += 1;
        while s_hash[0] > 0 && s_hash[1] > 0 && s_hash[2] > 0 {
            ans += n - right;
            s_hash[(s_b[left] - b'a') as usize] -= 1;
            left += 1;
        }
    }
    ans as _
}
// LeetCode #1331
pub fn array_rank_transform(arr: Vec<i32>) -> Vec<i32> {
    let n = arr.len();
    if n == 0 {
        return vec![];
    }
    // let mut map = HashMap::new();
    // let mut arrSorted = arr.clone();
    // arrSorted.sort_unstable();
    // let mut crrank = 1;
    // for i in 0..n {
    //     if i>0 && arrSorted[i]>arrSorted[i-1]{
    //         crrank+=1;
    //     }
    //     map.insert(arrSorted[i], crrank);
    // }
    // let mut ans = arr.clone();
    // for i in 0..n{
    //     ans[i] = map[&ans[i]];
    // }
    // ans
    //
    let mut ans = Vec::with_capacity(n);
    let mut arrSort = arr.clone();
    arrSort.sort_unstable();
    arrSort.dedup();
    for i in &arr {
        ans.push((arrSort.binary_search(i).unwrap() + 1) as i32);
    }
    ans
}

//LeetCode #2897
pub fn max_sum(nums: Vec<i32>, k: i32) -> i32 {
    const MOD: i64 = 1_000_000_007;
    let mut c = [0; 31];
    for &x in &nums {
        for b in 0..31 {
            if (x >> b) & 1 == 1 {
                c[b] += 1;
            }
        }
    }
    let mut ans: i64 = 0;
    for _ in 0..k {
        let mut v: i64 = 0;
        for b in (0..31).rev() {
            if c[b] > 0 {
                v |= 1i64 << b;
                c[b] -= 1;
            }
        }
        ans = (ans + v % MOD * (v % MOD)) % MOD;
    }
    ans as i32
}

//LeetCode 2913
pub fn sum_counts(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut ans = 0;
    let md = 1_000_000_007;
    use ::std::collections::HashSet;
    let mut stt = HashSet::new();
    for i in 0..n {
        stt.clear();
        for j in i..n {
            stt.insert(nums[j]);
            ans += stt.len().pow(2) as i64;
        }
    }
    (ans % md) as i32
}

//LeetCode 3551
pub fn min_swaps(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut digi_sum = vec![0; n];
    for i in 0..n {
        let mut tmp = nums[i];
        let mut sum = 0;
        while tmp > 0 {
            sum += tmp % 10;
            tmp /= 10;
        }
        digi_sum[i] = sum;
    }
    let mut indices: Vec<usize> = (0..n).collect();
    indices.sort_by_key(|&i| (digi_sum[i], nums[i]));

    let mut target_pos = vec![0; n];
    for (pos, &idx) in indices.iter().enumerate() {
        target_pos[idx] = pos;
    }
    let mut visited = vec![false; n];
    let mut cycles = 0;
    for i in 0..n {
        if !visited[i] {
            cycles += 1;
            let mut j = i;
            while !visited[j] {
                visited[j] = true;
                j = target_pos[j];
            }
        }
    }
    n as i32 - cycles
}
//Leetcode 2295
pub fn array_change(nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
    //On^2
    // let (n, m) = (nums.len(), operations.len());
    // let mut nums = nums;
    // for op in operations {
    //     if let Some(id) = nums.iter().position(|&x| x == op[0]) {
    //         nums[id] = op[1];
    //     }
    // }
    // nums

    let (n, m) = (nums.len(), operations.len());
    let mut nums = nums;
    use std::collections::HashMap;
    let mut map = HashMap::new();
    for (i, &v) in nums.iter().enumerate() {
        map.insert(v, i);
    }
    for op in operations {
        nums[map[&op[0]]] = op[1];
        map.insert(op[1], map[&op[0]]);
        map.remove(&op[0]);
    }
    nums
    // vector<int> arrayChange(vector<int>& nums, vector<vector<int>>& operations) {
    //     int m = operations.size();
    //     unordered_map<int,int> mp;
    //     for (int i = 0;i<nums.size();i++){
    //         mp[nums[i]] = i;
    //     }
    //     for (const auto& op : operations){
    //         int idx = mp[op[0]];
    //         nums[idx] = op[1];
    //         mp[op[1]] = idx;
    //         mp.erase(op[0]);
    //         }
    //     return nums;
    // }
}

//LeetCode 2301
pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
    let s = s.as_bytes();
    let s_n = s.len();
    let suub = sub.as_bytes();
    let sub_n = suub.len();

    if s_n < sub_n {
        return false;
    }

    // O(1) lookup table for ASCII characters: can_replace[old][new]
    let mut can_replace = [[false; 128]; 128];
    for m in mappings {
        can_replace[m[0] as usize][m[1] as usize] = true;
    }

    // Inclusive range (0..=s_n - sub_n) checks the final alignment too
    for i in 0..=s_n - sub_n {
        let mut cr_diff = true;
        for p in 0..sub_n {
            let s_char = s[p + i] as usize;
            let sub_char = suub[p] as usize;
            if s_char != sub_char && !can_replace[sub_char][s_char] {
                cr_diff = false;
                break;
            }
        }
        if cr_diff {
            return true;
        }
    }

    false
}
