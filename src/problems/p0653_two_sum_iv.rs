use std::{
  cell::RefCell,
  collections::{HashSet, VecDeque},
  rc::Rc,
};

use crate::utils::tree::TreeNode;

/// **653 - Two Sum IV - Input is a BST
///
/// Given the `root` of a binary search tree and an integer `true` *if there exist two elements in the BST such that their sum is equal to `k`, or `false` otherwise*.
///
/// **Constraints**
///
/// - The number of nodes in the tree is in the range `[1, 10^4]`.
/// - `-10^4 <= Node.val <= 10^4`
/// - `root` is guaranteed to be a **valid** binary search tree.
/// - `-10^5 <= k <= 10^5`
struct Solution {}

#[allow(dead_code)]
impl Solution {
  pub fn find_target(root: Option<Rc<RefCell<TreeNode>>>, k: i32) -> bool {
    let mut visited = HashSet::new();

    let mut queue = VecDeque::new();

    queue.push_back(root);

    while let Some(node) = queue.pop_front() {
      if let Some(rc) = node {
        if visited.contains(&(k - rc.borrow().val)) {
          return true;
        }

        visited.insert(rc.borrow().val);

        let borrow = rc.borrow_mut();

        queue.push_back(borrow.left.clone());
        queue.push_back(borrow.right.clone());
      }
    }

    false
  }
}

#[cfg(test)]
mod tests {
  use crate::{tree, utils::tree::to_tree};

  use super::*;

  #[test]
  fn test_1() {
    let root = tree![5, 3, 6, 2, 4, null, 7];
    let k = 9;

    let result = true;

    assert_eq!(Solution::find_target(root, k), result);
  }

  #[test]
  fn test_2() {
    let root = tree![5, 3, 6, 2, 4, null, 7];
    let k = 28;

    let result = false;

    assert_eq!(Solution::find_target(root, k), result);
  }
}
