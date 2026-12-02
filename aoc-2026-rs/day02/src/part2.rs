use itertools::Itertools;

pub fn solve(input: &str) -> i64 {
    const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    const N: i64 = PATTERN.len() as i64;

    let mut current_pos: i64 = 0; // Starting at 'r'
    let mut total_dist = 0;

    let mut instructions = input.trim().chars().collect::<Vec<_>>();
    instructions.sort();

    let distance_to_wp = |current, new_wp| {
        let new_wp_idx = PATTERN
            .iter()
            .position(|wp| *wp == new_wp)
            .expect("did not find waypoint") as i64;
        let mut d = new_wp_idx - current;
        if d < 1 {
            d += N;
        }
        d
    };

    while instructions.len() > 0 {
        let (next_wp, longest_distance) = instructions
            .iter()
            .unique()
            .map(|i| (i, distance_to_wp(current_pos, *i)))
            .sorted_by(|a, b| a.1.cmp(&b.1))
            .collect::<Vec<_>>()
            .last()
            .cloned()
            .expect("Failed to get distance");
        total_dist += longest_distance;
        current_pos = PATTERN
            .iter()
            .position(|wp| wp == next_wp)
            .expect("did not find new waypoint index") as i64;
        let remove_index = instructions
            .iter()
            .position(|i| i == next_wp)
            .expect("did not find instruction remove index");
        instructions.remove(remove_index);
    }

    total_dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part2() {
        let input = "rybryb";
        assert_eq!(solve(input), 32);
        let input = "vrvbvg";
        assert_eq!(solve(input), 33);
        let input = "groovyyoyo";
        assert_eq!(solve(input), 55);
        let input = "roygbvroygbvroygbv";
        assert_eq!(solve(input), 103);
    }
}
