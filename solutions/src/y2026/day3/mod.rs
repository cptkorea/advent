use crate::{AdventError, AdventProblem};
use advent_common::floodfill::construct_grid;

const TREE_CHAR: char = '#';

pub struct Day3;

/**
 * --- Day 3: Foggy Forest ---
 * The train comes to a stop in a large, misty forest. The Elves are here for petrichor, and they need the highest
 * quality petrichor possible. The best petrichor comes from natural forests, but the Elves are having trouble
 * remembering whether this part of the forest is natural or artificial.
 *
 * The local afforestation protocols call for trees in artificial forests to be somewhat evenly spaced, causing them
 * to sometimes appear in predictable arrangements. Even if the forest has been left unattended for a while, these
 * predictable arrangements can sometimes still be detected.
 */
impl AdventProblem for Day3 {
    type Answer = usize;

    fn run_part_1(&self, lines: Vec<String>) -> Result<Self::Answer, AdventError> {
        let grid = construct_grid(&lines);
        let cnt = count_squares(&grid);
        Ok(cnt)
    }

    fn run_part_2(&self, lines: Vec<String>) -> Result<Self::Answer, AdventError> {
        let grid = construct_grid(&lines);
        let cnt = count_squares_including_rotations(&grid);
        Ok(cnt)
    }
}

/**
 * For any given tree, let's assume WLOG that it is the top-left in a square configuration
 * at position (r, c) and check for any squares to the right in the same row r.
 *
 * e.g #           #
 *
 * Given these two trees, we compute the distance d between the two and check whether
 * (r+d, c) and (r+d, c+d) are also trees
 */
fn count_squares(grid: &[Vec<char>]) -> usize {
    let mut cnt = 0;
    let m = grid.len();

    for (r, row) in grid.iter().enumerate() {
        let trees = row
            .iter()
            .enumerate()
            .filter(|(_, &t)| t == TREE_CHAR)
            .map(|(c, _)| c)
            .collect::<Vec<_>>();

        let n = trees.len();
        for (i, &c1) in trees.iter().enumerate() {
            for j in (i + 1)..n {
                let c2 = trees[j];
                let d = c2 - c1;
                if r + d >= m {
                    continue;
                }

                if grid[r + d][c1] == TREE_CHAR && grid[r + d][c2] == TREE_CHAR {
                    cnt += 1;
                }
            }
        }
    }

    cnt
}

/**
 * For any given tree, let's assume WLOG that it is the top-left in a square configuration
 * at position (r1, c1) and compare against all possible rotated top-right trees with
 * row r2 > r1 and column c2 > c1 to avoid double counting
 *
 * e.g # (r1, c1)           
 *
 *           # (r2, c2)
 *
 * Given these two trees, we compute the horizontal distance h and vertical distance v
 * between the two and check whether the following points contain trees
 *
 * (r1+h, c1-v),  (r2 + h, c2 - v)
 */
fn count_squares_including_rotations(grid: &[Vec<char>]) -> usize {
    let mut cnt = count_squares(grid);
    let m = grid.len();

    let mut all_trees = Vec::new();

    // Step 1: Collect all points that are trees
    for (r, row) in grid.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            if v == TREE_CHAR {
                all_trees.push((r, c));
            }
        }
    }

    let n = all_trees.len();

    // Check pair-wise trees where r2 > r1 and c2 > c1
    for (i, &(r1, c1)) in all_trees.iter().enumerate() {
        for j in (i + 1)..n {
            let (r2, c2) = all_trees[j];
            if r2 <= r1 || c2 <= c1 {
                continue;
            }

            let (v, h) = (r2 - r1, c2 - c1);
            if r1 + h >= m || c1 < v || r2 + h >= m || c2 < v {
                continue;
            }

            if grid[r1 + h][c1 - v] == TREE_CHAR && grid[r2 + h][c2 - v] == TREE_CHAR {
                cnt += 1;
            }
        }
    }

    cnt
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_count_squares() {
        let cases = [
            ([".....", ".....", ".##..", ".##..", "....."], 1),
            (["#.###", ".##.#", "##.##", ".#.#.", ".##.#"], 1),
            (["#...#", ".....", ".....", ".....", "#...#"], 1),
            (["#.#.#", ".....", "#.#.#", ".....", "#.#.#"], 5),
            (["#####", "#####", "#####", "#####", "#####"], 30),
        ];

        for (lines, expected_cnt) in cases {
            let grid = construct_grid(&lines);
            assert_eq!(expected_cnt, count_squares(&grid));
        }
    }

    #[test]
    fn test_count_rotated_squares() {
        let cases = [
            (vec![".#...", "....#", ".....", "#....", "...#."], 1),
            (
                vec![
                    "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#",
                ],
                6,
            ),
            (
                vec![
                    "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#..",
                ],
                6,
            ),
            (
                vec![
                    "#######", "#######", "#######", "#######", "#######", "#######", "#######",
                ],
                196,
            ),
        ];

        for (lines, expected_cnt) in cases {
            let grid = construct_grid(&lines);
            assert_eq!(expected_cnt, count_squares_including_rotations(&grid));
        }
    }
}
