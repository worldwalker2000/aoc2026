use std::collections::HashMap;

fn part1(input: &str) -> i64 {
    let nums: Vec<i64> = input.lines()
        .map(|line| line.parse().unwrap())
        .collect();

    let mut counts = HashMap::new();

    for n in nums {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut keys: Vec<i64> = counts.values().copied().collect();
    keys.sort();

    // println!("{:?}", keys);

    let mut mul: i64 = 1;

    for (k, v) in counts {
        if v == *keys.iter().rev().nth(0).unwrap()
            || v == *keys.iter().rev().nth(1).unwrap()
            || v == *keys.iter().rev().nth(2).unwrap() {
                mul *= k;
            }
    }

    mul
}

fn part2(input: &str) -> i64 {
    let nums: Vec<i64> = input.lines()
        .map(|line| line.parse().unwrap())
        .collect();

    let mut counts = HashMap::new();

    for n in nums {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut keys: Vec<i64> = counts.values().copied().collect();
    keys.sort();

    // println!("{:?}", keys);

    let mut mul: i64 = 1;

    for (k, v) in counts {
        if v == *keys.iter().nth(0).unwrap()
            || v == *keys.iter().nth(1).unwrap()
            || v == *keys.iter().nth(2).unwrap() {
                mul *= k;
            }
    }

    mul

}

fn main() {
    let input = std::fs::read_to_string("inputs/input01.txt").unwrap();

    println!("Part 1: {} ", part1(&input));
    println!("Part 2: {} ", part2(&input));
}
