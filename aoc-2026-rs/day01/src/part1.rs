use std::collections::HashMap;

pub fn solve(input: &str) -> i64 {
    let mut ids = input
        .lines()
        .map(|line| line.parse::<i64>().unwrap())
        .fold(HashMap::<i64, i64>::new(), |mut acc, id| {
            acc.entry(id).and_modify(|e| *e += 1).or_insert(1);
            acc
        })
        .into_iter()
        .map(|(id, count)| (id, count))
        .collect::<Vec<(i64, i64)>>();
    ids.sort_by(|a, b| a.1.cmp(&b.1));
    ids.iter()
        .rev()
        .take(3)
        .map(|(id, _count)| *id)
        .product::<i64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = include_str!("../test.txt");
        assert_eq!(solve(input), 186276);
    }
}
