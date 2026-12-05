#[cfg(test)]
use aoc::println;

const WHICH_FILE: aoc::WhichFile = aoc::WhichFile::Main;

enum Op
{
	Num(i64),
	Mul(i64),
	Div(i64),
	Change(i64, i64),
	Oct,
	Bksp,
}

fn main()
{
	let file: Vec<String> = aoc::read_file("2026", "05", WHICH_FILE);
	part1(&file);
	part2(&file);
}

fn part1(file: &[String])
{
	let input: Vec<Op> = file[0]
		.split(' ')
		.map(|x| &x[1..x.len() - 1])
		.map(|x| {
			if x.len() == 1 {
				return Op::Num(x.parse().unwrap());
			};
			match x.chars().next().unwrap() {
				'0'..='9' => Op::Change(x[0..1].parse().unwrap(), x[3..4].parse().unwrap()),
				'*' => Op::Mul(x[1..2].parse().unwrap()),
				'/' => Op::Div(x[1..2].parse().unwrap()),
				'o' => Op::Oct,
				'b' => Op::Bksp,
				_ => unreachable!(),
			}
		})
		.collect();
	let mut numbers: std::collections::HashSet<i64> = std::collections::HashSet::new();

	run(&input, &mut numbers, 0, 0);
	let answer: i64 = numbers.iter().sum();

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 1: {}", answer);
}

fn part2(file: &[String])
{
	let input: Vec<Op> = file[0]
		.split(' ')
		.map(|x| &x[1..x.len() - 1])
		.map(|x| {
			if x.len() == 1 {
				return Op::Num(x.parse().unwrap());
			};
			match x.chars().next().unwrap() {
				'0'..='9' => Op::Change(x[0..1].parse().unwrap(), x[3..4].parse().unwrap()),
				'*' => Op::Mul(x[1..2].parse().unwrap()),
				'/' => Op::Div(x[1..2].parse().unwrap()),
				'o' => Op::Oct,
				'b' => Op::Bksp,
				_ => unreachable!(),
			}
		})
		.collect();
	let mut numbers: std::collections::HashSet<i64> = std::collections::HashSet::new();

	run2(&input, &mut numbers, 0);
	let answer: i64 = numbers.iter().sum();

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 2: {}", answer);
}

fn run(input: &[Op], numbers: &mut std::collections::HashSet<i64>, current: i64, depth: i64)
{
	if !numbers.insert(current) {
		// return;
	};
	if depth == 3 {
		return;
	}
	for o in input {
		match o {
			Op::Num(n) => {
				let mut s = if current == 0 {
					"0".to_string()
				} else {
					current.to_string()
				};
				s.push((*n as u8 + b'0') as char);
				run(input, numbers, s.parse().unwrap(), depth + 1);
			}
			Op::Mul(n) => {
				run(input, numbers, current * n, depth + 1);
			}
			Op::Div(n) => {
				run(input, numbers, current / n, depth + 1);
			}
			Op::Change(old, new) => {
				let mut s = if current == 0 {
					"0".to_string()
				} else {
					current.to_string()
				};
				s = s.replace((*old as u8 + b'0') as char, &((*new as u8 + b'0') as char).to_string());
				run(input, numbers, s.parse().unwrap_or(0), depth + 1);
			}
			Op::Oct => {
				let s = format!("{:o}", current);
				run(input, numbers, s.parse().unwrap_or(0), depth + 1);
			}
			Op::Bksp => {
				let mut s = if current == 0 {
					"0".to_string()
				} else {
					current.to_string()
				};
				s.pop();
				run(input, numbers, s.parse().unwrap_or(0), depth + 1);
			}
		}
	}
}

fn run2(input: &[Op], numbers: &mut std::collections::HashSet<i64>, current: i64)
{
	if current > 9999 {
		return;
	}
	if !numbers.insert(current) {
		return;
	};
	for o in input {
		match o {
			Op::Num(n) => {
				run2(input, numbers, current * 10 + n);
			}
			Op::Mul(n) => {
				run2(input, numbers, current * n);
			}
			Op::Div(n) => {
				run2(input, numbers, current / n);
			}
			Op::Change(old, new) => {
				let mut s = current.to_string();
				s = s.replace((*old as u8 + b'0') as char, &((*new as u8 + b'0') as char).to_string());
				let new = s.parse().unwrap_or(0);
				run2(input, numbers, new);
			}
			Op::Oct => {
				let s = format!("{:o}", current);
				run2(input, numbers, s.parse().unwrap_or(0));
			}
			Op::Bksp => {
				run2(input, numbers, current / 10);
			}
		}
	}
}

#[test]
fn test_part1_file1()
{
	let file: Vec<String> = aoc::read_file("2026", "05", aoc::WhichFile::Test(1));
	part1(&file);

	let result = {
		let mut gs = aoc::GLOBAL_STRING.lock().unwrap();
		std::mem::take(&mut *gs)
	};

	std::println!("{}", result);
	assert!(result.contains("Part 1: "))
}

#[test]
fn test_part2_file1()
{
	let file: Vec<String> = aoc::read_file("2026", "05", aoc::WhichFile::Test(1));
	part2(&file);

	let result = {
		let mut gs = aoc::GLOBAL_STRING.lock().unwrap();
		std::mem::take(&mut *gs)
	};

	std::println!("{}", result);
	assert!(result.contains("Part 2: "))
}

// #[test]
// fn test_part1_file2()
// {
// 	let file: Vec<String> = aoc::read_file("2026", "05", aoc::WhichFile::Test(2));
// 	part1(&file);
//
// 	let result = {
// 		let mut gs = aoc::GLOBAL_STRING.lock().unwrap();
// 		std::mem::take(&mut *gs)
// 	};
//
//	std::println!("{}", result);
// 	assert!(result.contains("Part 1: "))
// }
//
// #[test]
// fn test_part2_file2()
// {
// 	let file: Vec<String> = aoc::read_file("2026", "05", aoc::WhichFile::Test(2));
// 	part2(&file);
//
// 	let result = {
// 		let mut gs = aoc::GLOBAL_STRING.lock().unwrap();
// 		std::mem::take(&mut *gs)
// 	};
//
//	std::println!("{}", result);
// 	assert!(result.contains("Part 2: "))
// }
