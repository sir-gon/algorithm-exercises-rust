// @link Problem definition
// [[docs/hackerrank/interview_preparation_kit/dictionaries_and_hashmaps/count_triplets_1.md]]

// HackerRank doesn't have a Rust environment for this problem.

use std::collections::HashMap;

#[allow(non_snake_case)]
pub fn countTriplets(list: Vec<i32>, ratio: i32) -> i64 {

  let mut potential_twos = HashMap::new();
  let mut potential_threes = HashMap::new();
  let mut counter = 0;


  for &item in &list {
    if potential_threes.contains_key(&item) {
      counter += potential_threes[&item];
    }

    if potential_twos.contains_key(&item) {
      *potential_threes.entry(item * ratio).or_insert(0) += potential_twos[&item];
    }

    *potential_twos.entry(item * ratio).or_insert(0) += 1;
  }

  counter
}
