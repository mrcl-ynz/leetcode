/// **15 - 3Sum**
///
/// Given an integer array nums, return all the triplets `[nums[i], nums[j], nums[k]]` such that `i != j`, `i != k`, `j != k`, and `nums[i] + nums[j] + nums[k] == 0`.
///
/// Notice that the solution set must not contain duplicates
///
/// **Constraints:**
///
/// - `3 <= nums.length <= 3000`
/// - `-10^5 <= nums[i] <= 10^5`
struct Solution {}

#[allow(dead_code)]
impl Solution {
    pub fn three_sum(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        nums.sort();

        let mut result = vec![];

        for i in 0..nums.len() {
            if i > 0 && nums[i] == nums[i - 1] {
                continue;
            }

            let mut left = i + 1;
            let mut right = nums.len() - 1;

            while left < right {
                let sum = nums[i] + nums[left] + nums[right];

                if sum == 0 {
                    result.push(vec![nums[i], nums[left], nums[right]]);

                    loop {
                        left += 1;

                        if left >= right || nums[left] != nums[left - 1] {
                            break;
                        }
                    }
                }

                match sum < 0 {
                    true => left += 1,
                    false => right -= 1,
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let nums = vec![-1, 0, 1, 2, -1, -4];
        let result = vec![vec![-1, -1, 2], vec![-1, 0, 1]];

        assert_eq!(Solution::three_sum(nums), result);
    }

    #[test]
    fn test_2() {
        let nums = vec![0, 1, 1];
        let result: Vec<Vec<_>> = vec![];

        assert_eq!(Solution::three_sum(nums), result);
    }

    #[test]
    fn test_3() {
        let nums = vec![0, 0, 0];
        let result = vec![vec![0, 0, 0]];

        assert_eq!(Solution::three_sum(nums), result);
    }
}
