impl Solution {
    pub fn count_digit_occurrences(nums: Vec<i32>, digit: i32) -> i32 {
        let mut sum = 0;
        for &num in &nums {
            let mut num = num;
            while num > 0 {
                if num % 10 == digit {
                    sum += 1;
                }
                num /= 10;
            }
        }
        sum
    }
}