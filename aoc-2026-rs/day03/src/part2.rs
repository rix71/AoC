use itertools::Itertools;

pub fn solve(input: &str) -> usize {
    let map = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let rows = map.len();
    let cols = map[0].len();
    let is_tree = |r: usize, c: usize| map[r][c] == '#';
    let in_bounds = |r: i64, c: i64| (r >= 0) && (r < rows as i64) && (c >= 0) && (c < cols as i64);

    let trees = (0..rows)
        .cartesian_product(0..cols)
        .filter_map(|(r, c)| is_tree(r, c).then(|| (r, c)))
        .collect::<Vec<_>>();

    let mut squares = 0;
    for i in 0..trees.len() {
        let (r1, c1) = trees[i];
        for j in i + 1..trees.len() {
            let (r2, c2) = trees[j];
            if c2 <= c1 {
                continue;
            }
            let dx: i64 = c2 as i64 - c1 as i64;
            let dy: i64 = r2 as i64 - r1 as i64;
            let (r3, c3) = (r1 as i64 + dx, c1 as i64 - dy);
            let (r4, c4) = (r2 as i64 + dx, c2 as i64 - dy);
            if in_bounds(r3, c3)
                && in_bounds(r4, c4)
                && is_tree(r3 as usize, c3 as usize)
                && is_tree(r4 as usize, c4 as usize)
            {
                squares += 1;
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part2() {
        let input = include_str!("../test.txt");
        assert_eq!(solve(input), 0);
    }
}
