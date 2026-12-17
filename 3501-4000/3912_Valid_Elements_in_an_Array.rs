impl Solution {
    pub fn find_valid_elements(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut rmax = vec![0; n + 1];
        for i in (0..n).rev() {
            rmax[i] = rmax[i + 1].max(nums[i]);
        }
        let mut lmax = 0;
        let mut res = vec![];
        for i in 0..n {
            let num = nums[i];
            if num > lmax || num > rmax[i + 1] {
                res.push(num);
            }
            lmax = lmax.max(num);
        }
        res
    }
}