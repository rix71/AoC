pub fn solve(input: &str) -> usize {
    let map = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let rows = map.len();
    let cols = map[0].len();

    let is_tree = |r: usize, c: usize| map[r][c] == '#';

    let mut squares = 0;
    for r in 0..rows {
        for c in 0..cols {
            if is_tree(r, c) {
                for c2 in c + 1..cols {
                    let side = c2 - c;
                    if r + side < rows
                        && is_tree(r, c2)
                        && is_tree(r + side, c)
                        && is_tree(r + side, c2)
                    {
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(solve(input), 1);

        let input = "#..#
.##.
.##.
#..#";
        assert_eq!(solve(input), 2);

        let input = "#...#
.....
..#.#
.....
#.#.#";
        assert_eq!(solve(input), 2);

        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(solve(input), 5);
    }
}
