use std::collections::HashMap;

fn comp_dist(prev: i64, pos: i64) -> i64 {
    if prev < pos {
        pos - prev
    } else if pos - prev == 0 {
        6
    } else {
        6 - (prev-pos)
    }
}

fn part1(input: &str) -> i64 {
    let mut pos = 0;
    let mut dist = 0;

    for c in input.chars() {
        let n = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Not a valid program")
        };

        let prev = pos;
        pos += (n - pos) % 6;
        dist += comp_dist(prev, pos);
    }

    dist
}

fn part2(input: &str) -> i64 {
    let mut len = 0;

    let mut is: HashMap<i64, i64> = HashMap::new();

    for c in input.chars() {
        let n = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Not a valid program")
        };

        *is.entry(n).or_insert(0) += 1;
    }

    // Ik this code is not the optimal solution but my brain has been fried by
    // AI coding so this works
    let mut pos: i64 = 0;
    loop {
        let mut all_zero = true;
        let mut best: i64 = -1;
        let mut best_dist: i64 = -1;
        for (k, v) in is.iter() {
            if *v > 0 {
                let dist = comp_dist(pos, pos + (k - pos) % 6);
                if dist > best_dist {
                    best_dist = dist;
                    best = *k;
                }
                all_zero = false;
            }
        }

        if all_zero { break }

        *is.get_mut(&best).unwrap() -= 1;
        pos += (best-pos) % 6;
        len += best_dist;
    }

    len
}

fn main() {
    let input = std::fs::read_to_string("inputs/input02.txt").unwrap();

    println!("Part 1: {} ", part1(&input));
    println!("Part 2: {} ", part2(&input));
}