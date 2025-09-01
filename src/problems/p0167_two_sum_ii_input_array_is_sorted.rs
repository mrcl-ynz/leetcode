/// **167 - Two Sum II - Input Array Is Sorted**
///
/// Given a **1-indexed** array of integers `numbers` that is already ***sorted in non-decreasing order***, find two numbers such that they add up to a specific `target` number. Let these two numbers be `numbers[index1]` and `numbers[index2]` where `1 <= index1 < index2 <= numbers.length`.
///
/// *Return the indices of the two numbers, `index1` and `index2`, **added by one** as an integer array `[index1, index2]` of length 2*.
///
/// The tests are generated such that there is **exactly one solution**. You **may not** use the same element twice.
///
/// Your solution must use only constant extra space.
///
/// **Constraints:**
///
/// - `2 <= numbers.length <= 3 * 10^4`
/// - `-1000 <= numbers[i] <= 1000`
/// - numbers is sorted in **non-decreasing order**.
/// - `-1000 <= target <= 1000`
/// - The tests are generated such that there is **exactly one solution**.
struct Solution {}

#[allow(dead_code)]
impl Solution {
  pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
    let mut left = 0;
    let mut right = numbers.len() - 1;

    while left < right {
      let sum = numbers[left] + numbers[right];

      if sum == target {
        return vec![(left + 1) as i32, (right + 1) as i32];
      }

      match sum < target {
        true => left += 1,
        false => right -= 1,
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
    let numbers = vec![2, 7, 11, 15];
    let target = 9;

    let result = vec![1, 2];

    assert_eq!(Solution::two_sum(numbers, target), result);
  }

  #[test]
  fn test_2() {
    let numbers = vec![2, 3, 4];
    let target = 6;

    let result = vec![1, 3];

    assert_eq!(Solution::two_sum(numbers, target), result);
  }

  #[test]
  fn test_3() {
    let numbers = vec![-1, 0];
    let target = -1;

    let result = vec![1, 2];

    assert_eq!(Solution::two_sum(numbers, target), result);
  }
}
