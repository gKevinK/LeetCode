struct Bit {
    n: usize,
    t: Vec<i64>,
}

impl Bit {
    fn new(n: usize) -> Self {
        Self { n, t: vec![0; n + 2] }
    }

    fn update(&mut self, mut i: usize, v: i64) {
        while i <= self.n {
            self.t[i] = self.t[i].max(v);
            i += i & (!i + 1);
        }
    }

    fn query(&self, mut i: usize) -> i64 {
        let mut res = 0i64;
        while i > 0 {
            res = res.max(self.t[i]);
            i &= i - 1;
        }
        res
    }
}

impl Solution {
    pub fn max_alternating_sum(nums: Vec<i32>, k: i32) -> i64 {
        let n = nums.len();
        let ku = k as usize;
        let mut sorted = nums.clone();
        sorted.sort();
        sorted.dedup();
        let mut rank = nums.iter().map(|v| sorted.partition_point(|x| *x < *v) + 1).collect::<Vec<_>>();
        let m = sorted.len();

        let mut bit_l = Bit::new(m);
        let mut bit_h = Bit::new(m);
        let mut dp = vec![(0i64, 0i64); n];
        let mut res = 0;
        for i in 0..n {
            if i >= ku {
                let j = i - ku;
                let c = rank[j];
                bit_l.update(c, dp[j].0);
                bit_h.update(m - c + 1, dp[j].1);
            }

            let c = rank[i];
            let v = nums[i] as i64;
            let best0 = bit_h.query(m - c);
            let best1 = bit_l.query(c - 1);
            dp[i] = (best0 + v, best1 + v);
            res = res.max(dp[i].0).max(dp[i].1);
        }
        res
    }
}