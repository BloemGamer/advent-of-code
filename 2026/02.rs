#[cfg(test)]
use aoc::println;

const WHICH_FILE: aoc::WhichFile = aoc::WhichFile::Main;

fn main()
{
	let file: Vec<String> = aoc::read_file("2026", "02", WHICH_FILE);
	part1(&file);
	part2(&file);
}

fn part1(file: &[String])
{
	let mut answer: i64 = 0;

	for c in file[0].chars() {
		let n = match c {
			'r' => 0,
			'o' => 1,
			'y' => 2,
			'g' => 3,
			'b' => 4,
			'v' => 5,
			_ => unreachable!(),
		};
		let steps = n - answer % 6;
		answer += if steps <= 0 { 6 + steps } else { steps };
	}

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 1: {}", answer);
}

fn part2(file: &[String])
{
	let mut answer: i64 = 0;

	let mut input = file[0].clone().chars().collect::<Vec<_>>();
	input.sort_by(|&a, &b| {
		fn n(c: char) -> i64
		{
			match c {
				'r' => 6,
				'o' => 1,
				'y' => 2,
				'g' => 3,
				'b' => 4,
				'v' => 5,
				_ => unreachable!(),
			}
		}

		n(b).cmp(&n(a))
	});

	for c in input {
		let n = match c {
			'r' => 0,
			'o' => 1,
			'y' => 2,
			'g' => 3,
			'b' => 4,
			'v' => 5,
			_ => unreachable!(),
		};
		let steps = n - answer % 6;
		answer += if steps <= 0 { 6 + steps } else { steps };
	}

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 2: {}", answer);
}

#[test]
fn test_part1_file1()
{
	let file: Vec<String> = aoc::read_file("2026", "02", aoc::WhichFile::Test(1));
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
	let file: Vec<String> = aoc::read_file("2026", "02", aoc::WhichFile::Test(1));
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
// 	let file: Vec<String> = aoc::read_file("2026", "02", aoc::WhichFile::Test(2));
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
// 	let file: Vec<String> = aoc::read_file("2026", "02", aoc::WhichFile::Test(2));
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
