advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .split(",")
            .filter_map(|x| x.split_once("-"))
            .map(|x| (x.0.parse::<u64>().unwrap()..x.1.parse::<u64>().unwrap() + 1))
            .map(|x| {
                x.filter(|x| {
                    if x.to_string().len().rem_euclid(2) != 0 {
                        return false;
                    }
                    let x_str = x.to_string();
                    let split = x_str.split_at(x_str.len().div_euclid(2));
                    split.0 == split.1
                })
                .sum::<u64>()
            })
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(
        input
            .split(",")
            .filter_map(|x| x.split_once("-"))
            .map(|x| (x.0.parse::<u64>().unwrap()..x.1.parse::<u64>().unwrap() + 1))
            .map(|x| {
                x.filter(|x| {
                    let x_str = x.to_string();
                    (1..x_str.len() / 2 + 1)
                        .filter(|x| x_str.len().rem_euclid(*x) == 0)
                        .filter(|x| {
                            let split = x_str.split_at(*x);
                            split.0.repeat(x_str.len().div_euclid(*x)) == x_str
                        })
                        .sum::<usize>()
                        != 0
                })
                .sum::<u64>()
            })
            .sum(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1227775554));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4174379265));
    }
}
