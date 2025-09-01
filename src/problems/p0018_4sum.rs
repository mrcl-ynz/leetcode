/// **18 - 4Sum**
///
/// Given an array `nums` of `n` integers, return *an array of all the unique quadruplets* `[nums[a], nums[b], nums[c], nums[d]]` such that:
///
/// - 0 <= a, b, c, d < n
/// - a, b, c, and d are distinct.
/// - nums[a] + nums[b] + nums[c] + nums[d] == target
///
/// You may return the answer in **any order**.
///
/// Input: nums = [2,2,2,2,2], target = 8
/// Output: [[2,2,2,2]]
///  
///
/// **Constraints:**
///
/// - `1 <= nums.length <= 200`
/// - `-10^9 <= nums[i] <= 10^9`
/// - `-10^9 <= target <= 10^9`
struct Solution {}

#[allow(dead_code)]
impl Solution {
  pub fn four_sum(mut nums: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
    let mut result = vec![];

    nums.sort();

    for i in 0..nums.len() {
      if i > 0 && nums[i] == nums[i - 1] {
        continue;
      }

      for j in i + 1..nums.len() {
        if j > i + 1 && nums[j] == nums[j - 1] {
          continue;
        }

        let mut left = j + 1;
        let mut right = nums.len() - 1;

        while left < right {
          let sum: i64 =
            [i, j, left, right].iter().map(|&x| i64::from(nums[x])).sum();

          if sum == target as i64 {
            result.push(vec![nums[i], nums[j], nums[left], nums[right]]);

            left += 1;
            while left < right && nums[left] == nums[left - 1] {
              left += 1;
            }
          } else {
            match sum < target as i64 {
              true => left += 1,
              false => right -= 1,
            }
          }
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
    let nums = vec![1, 0, -1, 0, -2, 2];
    let target = 0;

    let result = vec![vec![-2, -1, 1, 2], vec![-2, 0, 0, 2], vec![-1, 0, 0, 1]];

    assert_eq!(Solution::four_sum(nums, target), result);
  }

  #[test]
  fn test_2() {
    let nums = vec![2, 2, 2, 2, 2];
    let target = 8;

    let result = vec![vec![2, 2, 2, 2]];

    assert_eq!(Solution::four_sum(nums, target), result);
  }

  #[test]
  fn test_3() {
    let nums = vec![1000000000, 1000000000, 1000000000, 1000000000];
    let target = -294967296;

    let result: Vec<Vec<_>> = vec![];

    assert_eq!(Solution::four_sum(nums, target), result);
  }
}
