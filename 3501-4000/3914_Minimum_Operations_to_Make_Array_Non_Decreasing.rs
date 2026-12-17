impl Solution {
    pub fn min_operations(nums: Vec<i32>) -> i64 {
        let n = nums.len();
        let mut res = 0i64;
        for i in 0..(n - 1) {
            res += 0.max(nums[i] - nums[i + 1]) as i64;
        }
        res
    }
}