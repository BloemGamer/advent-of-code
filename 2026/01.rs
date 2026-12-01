#[cfg(test)]
use aoc::println;

const WHICH_FILE: aoc::WhichFile = aoc::WhichFile::Main;

fn main()
{
	let file: Vec<String> = aoc::read_file("2026", "01", WHICH_FILE);
	part1(&file);
	part2(&file);
}

fn part1(file: &[String])
{
	let mut v: Vec<i64> = vec![0; 1000];
	for n in file.iter().map(|x| x.parse::<usize>().unwrap()) {
		v[n] += 1;
	}
	let mut tmp: Vec<(usize, i64)> = v.iter().enumerate().map(|(i, x)| (i, *x)).collect::<Vec<_>>();
	tmp.sort_by_key(|(_, a)| *a);
	let answer: usize = tmp.iter().rev().take(3).map(|(x, _)| *x).product();

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 1: {}", answer);
}

fn part2(file: &[String])
{
	let mut v: Vec<i64> = vec![0; 1000];
	for n in file.iter().map(|x| x.parse::<usize>().unwrap()) {
		v[n] += 1;
	}
	let mut tmp: Vec<(usize, i64)> = v.iter().enumerate().map(|(i, x)| (i, *x)).collect::<Vec<_>>();
	tmp.sort_by_key(|(_, a)| *a);
	let answer: usize = tmp.iter().filter(|(_, x)| *x != 0).take(3).map(|(x, _)| *x).product();

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 2: {}", answer);
}

#[test]
fn test_part1_file1()
{
	let file: Vec<String> = aoc::read_file("2026", "01", aoc::WhichFile::Test(1));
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
	let file: Vec<String> = aoc::read_file("2026", "01", aoc::WhichFile::Test(1));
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
// 	let file: Vec<String> = aoc::read_file("2026", "01", aoc::WhichFile::Test(2));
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
// 	let file: Vec<String> = aoc::read_file("2026", "01", aoc::WhichFile::Test(2));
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
