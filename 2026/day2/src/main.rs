use anyhow::{Ok, Result};
use std::collections::HashMap;
use std::fs;

fn main() {
    //--- PART 1 ---//
    assert_eq!(execute(&"roygbv".to_string()), 11);
    assert_eq!(execute(&"vbgyor".to_string()), 30);
    assert_eq!(execute(&"vvvvvv".to_string()), 35);

    let input = load_file().expect("fail to load");
    let part1 = execute(&input);
    println!("result for part 1 :{}", part1);
    //--- PART 2 ---//
    assert_eq!(rearrange(&"vrvbvg".to_string()), "rvvvbg");
    assert_eq!(rearrange(&"rybryb".to_string()), "rrbbyy");
    assert_eq!(execute(&rearrange(&"groovyyoyo".to_string())), 55);
    assert_eq!(execute(&rearrange(&"roygbvroygbvroygbv".to_string())), 103);

    let part2 = execute(&rearrange(&input));
    println!("result for part 2 :{}", part2);
}

fn rearrange(input: &String) -> String {
    // use hashmap so we only dealing with 6 char
    let mut id: HashMap<char, u32> = HashMap::new();

    for c in input.chars().filter(|&c| c != '\n') {
        id.entry(c).and_modify(|e| *e += 1).or_insert(1);
    }
    let rev_wpoints: Vec<char> = vec!['r', 'v', 'b', 'g', 'y', 'o'];
    let mut key_map: Vec<char> = Vec::default();

    //dbg!(&id);
    for &r in &rev_wpoints {
        for (&k, &v) in &id {
            if r == k {
                if v > 1 {
                    for _ in 0..v {
                        key_map.push(k);
                    }
                } else {
                    key_map.push(k);
                }
            }
        }
    }

    //dbg!(&key_map);
    let string: String = key_map.into_iter().collect();
    string
}

fn execute(input: &String) -> usize {
    let mut points: Vec<char> = Vec::new();

    for x in input.split("").filter(|f| !f.is_empty() && *f != "\n") {
        let y = x.parse().unwrap();
        points.push(y);
    }
    // dbg!(&points);

    let mut start: char = 'r';
    let mut end: char = char::default();

    let mut capture: usize = 0;
    //dbg!(&capture);

    for p in points.iter_mut() {
        if start == '\0' {
            end = *p;
            capture += count(start, end);
        } else if end == '\0' {
            end = *p;
            capture += count(start, end);
        } else {
            //todo!("move end to start value, then insert p as new end value")
            start = end;
            end = *p;
            capture += count(start, end);
        }
    }
    //dbg!(&capture);
    //println!();
    capture
}

fn count(start: char, end: char) -> usize {
    let mut waypoints: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v', 'r', 'o', 'y', 'g', 'b', 'v'];
    //dbg!(start);
    //dbg!(end);

    // find starting point then adjust the start index to 0
    let find_start = waypoints.iter().position(|&c| c == start).unwrap();
    //dbg!(find_start);
    if start == end {
        return 6;
    } else if find_start == 0 {
        // skip
    } else {
        // adjusting start index
        for _ in 0..find_start {
            waypoints.remove(0);
        }
    }
    // dbg!(&waypoints);

    // find end index
    let index = waypoints.iter().position(|&c| c == end);
    // dbg!(&index.unwrap());
    index.expect("should return number")
}

fn load_file() -> Result<String> {
    let content: String = fs::read_to_string("input/y2026d2.txt")?;
    Ok(content)
}
