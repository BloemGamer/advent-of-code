#[cfg(test)]
use aoc::println;

const WHICH_FILE: aoc::WhichFile = aoc::WhichFile::Main;

fn main()
{
	let file: Vec<String> = aoc::read_file("2026", "08", WHICH_FILE);
	part1(&file);
	part2(&file);
}

fn part1(file: &[String])
{
	let mut input: Vec<u8> = file[0].split(' ').next_back().unwrap().bytes().collect();
	let start: usize = file[1].split(' ').next_back().unwrap().parse().unwrap();
	let length: usize = file[2].split(' ').next_back().unwrap().parse().unwrap();
	for cl in 1usize.. {
		if input.len() >= start + length {
			break;
		}
		let tmp = input[(cl - 1)..(cl - 1 + cl)]
			.iter()
			.copied()
			.rev()
			.collect::<Vec<u8>>();
		input.extend(tmp.iter());
	}

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!(
		"Part 1: {}",
		input[start - 1..(start + length - 1)]
			.iter()
			.map(|x| *x as char)
			.collect::<String>()
	);
}

fn part2(file: &[String])
{
	let mut input: Vec<u8> = file[0].split(' ').next_back().unwrap().bytes().collect();
	let start: usize = file[1].split(' ').next_back().unwrap().parse::<usize>().unwrap() + 100000000000000;
	let length: usize = file[2].split(' ').next_back().unwrap().parse().unwrap();

	let mut ans: Vec<u8> = Vec::new();

	for idx in start..(start + length) {
		ans.push(get_char(&input, idx - 1));
	}

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 2: {}", ans.iter().map(|x| *x as char).collect::<String>());
}

fn get_char(input: &[u8], idx: usize) -> u8
{
	if idx < input.len() {
		return input[idx];
	}

	let mut start_block = input.len();
	let mut cl = 1;

	while start_block + cl <= idx {
		start_block += cl;
		cl += 1;
	}

	let offset = idx - start_block;
	let n_idx = 2 * cl - 2 - offset;

	get_char(input, n_idx)
}

#[test]
fn test_part1_file1()
{
	let file: Vec<String> = aoc::read_file("2026", "08", aoc::WhichFile::Test(1));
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
	let file: Vec<String> = aoc::read_file("2026", "08", aoc::WhichFile::Test(1));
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
// 	let file: Vec<String> = aoc::read_file("2026", "08", aoc::WhichFile::Test(2));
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
// 	let file: Vec<String> = aoc::read_file("2026", "08", aoc::WhichFile::Test(2));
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
