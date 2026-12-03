use std::collections::HashMap;
use std::fs;
use std::num::ParseIntError;

fn main() {
    let _ = part_1();
    let _ = part_2();
}

fn part_1() -> Result<(), Box<dyn std::error::Error>> {
    let numbers: Vec<u32> = load_file()?;

    let mut id: HashMap<u32, u32> = HashMap::new();

    for n in numbers {
        id.entry(n).and_modify(|e| *e += 1).or_insert(1);
    }

    //dbg!(&id);
    let mut three: Vec<u32> = Vec::new();
    for _ in 0..3 {
        let top = &id.iter().max_by_key(|&(_, &v)| v).map(|(&k, _)| k).unwrap();
        three.push(*top);
        id.remove(&top);
    }
    //dbg!(three);

    let multiplied = three[0] * three[1] * three[2];
    //assert_eq!(186276, multiplied);
    println!("result part 1: {}", multiplied);

    Ok(())
}

fn part_2() -> Result<(), Box<dyn std::error::Error>> {
    let numbers: Vec<u32> = load_file()?;

    let mut id: HashMap<u32, u32> = HashMap::new();

    for n in numbers {
        id.entry(n).and_modify(|e| *e += 1).or_insert(1);
    }

    //dbg!(&id);
    let mut three: Vec<u32> = Vec::new();
    for _ in 0..3 {
        let top = &id.iter().min_by_key(|&(_, &v)| v).map(|(&k, _)| k).unwrap();
        three.push(*top);
        id.remove(&top);
    }
    //dbg!(&three);

    let multiplied = three[0] * three[1] * three[2];
    //assert_eq!(193050, multiplied);
    println!("result part 2: {}", multiplied);

    Ok(())
}

fn load_file() -> Result<Vec<u32>, Box<dyn std::error::Error>> {
    // test input
    //let content: String = fs::read_to_string("2026/day1/src/test.txt")?;

    // real input
    let content: String = fs::read_to_string("input/y2026d1.txt")?;
    let numbers: Result<Vec<u32>, ParseIntError> = content
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.parse::<u32>())
        .collect();
    //dbg!(&numbers);
    Ok(numbers?)
}
