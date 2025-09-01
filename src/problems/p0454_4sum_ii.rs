use std::collections::HashMap;

/// **454 - 4Sum II**
///
/// Given four integer arrays `nums1`, `nums2`, `nums3`, and `nums4` all of length `n`, return the number of tuples `(i, j, k, l)` such that:
///
/// - `0 <= i, j, k, l < n`
/// - `nums1[i] + nums2[j] + nums3[k] + nums4[l] == 0`
///
/// **Constraints:**
///
/// - n == nums1.length
/// - n == nums2.length
/// - n == nums3.length
/// - n == nums4.length
/// - 1 <= n <= 200
/// - -2^28 <= nums1[i], nums2[i], nums3[i], nums4[i] <= 2^28
struct Solution {}

#[allow(dead_code)]
impl Solution {
  pub fn four_sum_count(
    nums1: Vec<i32>, nums2: Vec<i32>, nums3: Vec<i32>, nums4: Vec<i32>,
  ) -> i32 {
    let mut visited = HashMap::new();

    nums1.iter().flat_map(|x| nums2.iter().map(move |y| (x, y))).for_each(
      |(x, y)| {
        visited.entry(x + y).and_modify(|c| *c += 1).or_insert(1);
      },
    );

    nums3
      .iter()
      .flat_map(|z| nums4.iter().map(move |w| (z, w)))
      .filter_map(|(z, w)| visited.get(&-(z + w)))
      .sum()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_1() {
    let nums1 = vec![1, 2];
    let nums2 = vec![-2, -1];
    let nums3 = vec![-1, 2];
    let nums4 = vec![0, 2];

    let result = 2;

    assert_eq!(Solution::four_sum_count(nums1, nums2, nums3, nums4), result);
  }

  #[test]
  fn test_2() {
    let nums1 = vec![0];
    let nums2 = vec![0];
    let nums3 = vec![0];
    let nums4 = vec![0];

    let result = 1;

    assert_eq!(Solution::four_sum_count(nums1, nums2, nums3, nums4), result);
  }
}
