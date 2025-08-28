use std::collections::HashMap;

/// **1 - Two Sum**
///
/// Given an array of integers `nums` and an integer `target`, return *indices of the two numbers such that they add up to `target`*.
/// You may assume that each input would have ***exactly* one solution**, and you may not use the *same* element twice.
///
/// **Constraints:**
///
/// - `2 <= nums.length <= 10^4`
/// - `-10^9 <= nums[i] <= 10^9`
/// - `-10^9 <= target <= 10^9`
/// - **Only one valid answer exists**.
struct Solution {}

#[allow(dead_code)]
impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut visited = HashMap::new();

        for (i, x) in nums.iter().enumerate() {
            match visited.get(&(target - x)) {
                Some(&j) => return vec![j, i as i32],
                None => {
                    visited.insert(x, i as i32);
                }
            }
        }

        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let nums = vec![2, 7, 11, 15];
        let target = 9;

        let result = vec![0, 1];

        assert_eq!(Solution::two_sum(nums, target), result);
    }

    #[test]
    fn test_2() {
        let nums = vec![3, 2, 4];
        let target = 6;

        let result = vec![1, 2];

        assert_eq!(Solution::two_sum(nums, target), result);
    }

    #[test]
    fn test_3() {
        let nums = vec![3, 3];
        let target = 6;

        let result = vec![0, 1];

        assert_eq!(Solution::two_sum(nums, target), result);
    }
}
