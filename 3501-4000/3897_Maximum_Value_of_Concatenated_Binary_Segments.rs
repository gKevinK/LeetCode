const MOD: i64 = 1_000_000_007;

impl Solution {
    pub fn max_value(nums1: Vec<i32>, nums0: Vec<i32>) -> i32 {
        let n = nums1.len();
        let mut one = 0;
        let mut zero = 0;
        let mut other = Vec::with_capacity(n);
        for i in 0..n {
            let n1 = nums1[i];
            let n0 = nums0[i];
            if n0 == 0 {
                one += n1;
            } else if n1 == 0 {
                zero += n0;
            } else {
                other.push((n1, n0));
            }
        }
        other.sort_unstable_by_key(|&(n1, n0)| (-n1, n0));

        let mut res = Self::pow(2, one as i64) - 1;
        for &(n1, n0) in &other {
            let p1 = Self::pow(2, n1 as i64);
            res = ((res * p1) + p1 - 1) % MOD;
            let p0 = Self::pow(2, n0 as i64);
            res = (res * p0) % MOD;
        }
        res = (res * Self::pow(2, zero as i64)) % MOD;
        res as _
    }

    fn pow(mut a: i64, mut b: i64) -> i64 {
        let mut ans = 1i64;
        a %= MOD;
        while b > 0 {
            if b & 1 == 1 {
                ans = (ans % MOD) * (a % MOD) % MOD;
            }
            b /= 2;
            a = (a % MOD) * (a % MOD) % MOD;
        }
        ans
    }
}