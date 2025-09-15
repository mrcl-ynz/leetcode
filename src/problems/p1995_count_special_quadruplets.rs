/// **1995 - Count Special Quadruplets**
///
/// Given a **0-indexed** integer array `nums`, return *the number of **distinct** quadruplets `(a, b, c, d)` such that*:
///
/// - `nums[a] + nums[b] + nums[c] == nums[d]`, and
/// - `a < b < c < d`
///
/// **Constraints:**
///
/// - `4 <= nums.length <= 50`
/// - `1 <= nums[i] <= 100`
struct Solution {}

#[allow(dead_code)]
impl Solution {
  pub fn count_quadruplets(nums: Vec<i32>) -> i32 {
    let mut count = 0;

    for i in 0..nums.len() {
      for j in i + 1..nums.len() {
        for k in j + 1..nums.len() {
          for l in k + 1..nums.len() {
            if nums[i] + nums[j] + nums[k] == nums[l] {
              count += 1;
            }
          }
        }
      }
    }

    count
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_1() {
    let nums = vec![1, 2, 3, 6];
    let result = 1;

    assert_eq!(Solution::count_quadruplets(nums), result);
  }

  #[test]
  fn test_2() {
    let nums = vec![3, 3, 6, 4, 5];
    let result = 0;

    assert_eq!(Solution::count_quadruplets(nums), result);
  }

  #[test]
  fn test_3() {
    let nums = vec![1, 1, 1, 3, 5];
    let result = 4;

    assert_eq!(Solution::count_quadruplets(nums), result);
  }
}
