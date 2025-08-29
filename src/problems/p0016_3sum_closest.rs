/// **16 - 3Sum Closest**
///
/// Given an integer array `nums` of length `n` and an integer `target`, find three integers in
/// `nums` such that the sum is closest to `target`.
///
/// *Return the sum of the three integers*.
///
/// You may assume that each input would have exactly one solution.
///
/// **Constraints:**
///
/// - `3 <= nums.length <= 500`
/// - `1000 <= nums[i] <= 1000`
/// - `-10^4 <= target <= 10^4`
struct Solution {}

impl Solution {
    pub fn three_sum_closest(nums: Vec<i32>, target: i32) -> i32 {
        let mut closest = nums[0] + nums[1] + nums[2];

        for i in 0..nums.len() {
            let mut left = i + 1;
            let mut right = nums.len() - 1;

            while left < right {
                let sum = nums[i] + nums[left] + nums[right];

                if sum == target {
                    return sum;
                }

                if (target - sum).abs() < (target - closest).abs() {
                    closest = sum
                }

                match sum < target {
                    true => left += 1,
                    false => right -= 1,
                }
            }
        }

        closest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let nums = vec![-1, 2, 1, -4];
        let target = 1;

        let result = 2;

        assert_eq!(Solution::three_sum_closest(nums, target), result)
    }

    #[test]
    fn test_2() {
        let nums = vec![0, 0, 0];
        let target = 1;

        let result = 0;

        assert_eq!(Solution::three_sum_closest(nums, target), result)
    }
}
