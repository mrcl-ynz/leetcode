use std::collections::HashMap;

/// **560 - Subarray Sum Equals K**
///
/// Given an array of integers `nums` and an integer `k`, return *the total number of subarrays whose sum equals to* `k`.
///
/// A subarray is a contiguous **non-empty** sequence of elements within an array.
///
/// **Constraints:**
///
/// - `1 <= nums.length <= 2 * 10^4`
/// - `-1000 <= nums[i] <= 1000`
/// - `-10^7 <= k <= 10^7`
struct Solution {}

#[allow(dead_code)]
impl Solution {
  pub fn subarray_sum(nums: Vec<i32>, k: i32) -> i32 {
    let mut prefix_sums = HashMap::new();

    let mut sum = 0;
    nums
      .iter()
      .map(|&x| {
        sum += x;

        let count = prefix_sums.get(&(sum - k)).unwrap_or(&0)
          + if sum == k { 1 } else { 0 };

        prefix_sums.entry(sum).and_modify(|c| *c += 1).or_insert(1);

        count
      })
      .sum()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_1() {
    let nums = vec![1, 1, 1];
    let k = 2;

    let result = 2;

    assert_eq!(Solution::subarray_sum(nums, k), result);
  }

  #[test]
  fn test_2() {
    let nums = vec![1, 2, 3];
    let k = 3;

    let result = 2;

    assert_eq!(Solution::subarray_sum(nums, k), result);
  }

  #[test]
  fn test_3() {
    let nums = vec![1, 2, 1, 2, 1];
    let k = 3;

    let result = 4;

    assert_eq!(Solution::subarray_sum(nums, k), result);
  }
}
