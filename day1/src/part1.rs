use std::collections::HashMap;

#[allow(unused_variables)]
fn parse(lines: Vec<&str>) -> HashMap<String, u32> {
    let mut counter: HashMap<String, u32> = HashMap::new();
    for line in lines {
        let trimmed_line = line.trim().to_lowercase();
        *counter.entry(trimmed_line).or_insert(0) += 1;
    }
    counter
}

#[allow(unused_variables)]
pub fn run(input: &str) -> u32 {
    let lines = input.lines().collect::<Vec<_>>();
    let counted = parse(lines);
    let mut counted_list: Vec<(&String, &u32)> = counted.iter().collect();
    counted_list.sort_by(|a, b| a.1.cmp(b.1));
    let mut result: u32 = counted_list.pop().unwrap().0.parse().unwrap();
    dbg!(&counted_list);
    println!("{result}");
    for i in 0..2 {
        let num: u32 = counted_list.pop().unwrap().0.parse().unwrap();
        println!("{num}");
        result *= num;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::run;
    use std::fs;

    #[test]
    fn test_part1() {
        let example_content = fs::read_to_string("example_input1.txt").unwrap();
        assert_eq!(run(&example_content), 186276);
    }
}
