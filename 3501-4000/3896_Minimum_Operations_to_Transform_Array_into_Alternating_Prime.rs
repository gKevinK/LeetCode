impl Solution {
    pub fn min_operations(nums: Vec<i32>) -> i32 {
        use std::sync::LazyLock;
        static primes: LazyLock<Vec<bool>> = LazyLock::new(|| {
            let mut p = vec![true; 100_100];
            p[0] = false;
            p[1] = false;
            for i in 2..=p.len().isqrt() {
                if p[i] {
                    let mut j = i * i;
                    while j < p.len() {
                        p[j] = false;
                        j += i;
                    }
                }
            }
            p
        });
        static nextp: LazyLock<Vec<i32>> = LazyLock::new(|| {
            let mut next = vec![0; 100_100];
            let mut last = 100_100;
            for i in (0..100_100).rev() {
                if primes[i] {
                    last = i as i32;
                }
                next[i] = last;
            }
            next
        });

        let mut ops = 0;
        for i in 0..nums.len() {
            let mut num = nums[i];
            if i % 2 == 0 {
                ops += nextp[num as usize] - num;
            } else {
                while primes[num as usize] == true {
                    num += 1;
                    ops += 1;
                }
            }
        }
        ops
    }
}