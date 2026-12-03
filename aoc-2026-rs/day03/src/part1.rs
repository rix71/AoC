use std::collections::HashSet;

pub fn solve(input: &str) -> usize {
    println!("{input}");
    let map = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    println!("map = {map:?}");
    let rows = map.len();
    let cols = map[0].len();
    let mut trees = Vec::default();
    for r in 0..rows {
        for c in 0..cols {
            if map[r][c] == '#' {
                println!("Found tree at {r}, {c}");
                trees.push((r, c));
            }
        }
    }
    let mut squares = 0;
    for tree in trees.iter() {
        let (r1, c1) = tree;
        let mut seen: HashSet<(usize, usize)> = HashSet::default();
        if let Some((r2, c2)) = trees
            .iter()
            .find(|(r, c)| (c > c1) && (r == r1) && !seen.contains(&(*r, *c)))
        {
            seen.insert((*r2, *c2));
            let hdist = c2 - c1;
            let rbottom = r1 + hdist;
            if rbottom > rows {
                continue;
            }
            println!("r1 = {r1}, c1 = {c1}, r2 = {r2}, c2 = {c2}, rbottom = {rbottom}");
            if map[rbottom][*c1] == '#' && map[rbottom][*c2] == '#' {
                println!("Found square");
                squares += 1;
            }
        } else {
            continue;
        }
    }
    println!("Squares = {squares}");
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
