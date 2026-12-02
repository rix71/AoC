pub fn solve(input: &str) -> i64 {
    const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    const N: i64 = PATTERN.len() as i64;

    let mut current_pos: i64 = 0; // Starting at 'r'
    let mut total_dist = 0;
    for new_wp in input.chars() {
        if new_wp == '\n' {
            break;
        }
        let new_wp_idx = PATTERN
            .iter()
            .position(|wp| *wp == new_wp)
            .expect("did not find waypoint") as i64;
        let mut d = new_wp_idx - current_pos;
        if d < 1 {
            d += N;
        }
        total_dist += d;
        current_pos = new_wp_idx;
    }
    total_dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = include_str!("../test.txt");
        assert_eq!(solve(input), 16);
        let input = include_str!("../test2.txt");
        assert_eq!(solve(input), 11);
        let input = include_str!("../test3.txt");
        assert_eq!(solve(input), 30);
        let input = include_str!("../test4.txt");
        assert_eq!(solve(input), 35);
    }
}
