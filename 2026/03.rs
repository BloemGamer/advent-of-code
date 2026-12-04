#[cfg(test)]
use aoc::println;

const WHICH_FILE: aoc::WhichFile = aoc::WhichFile::Main;

fn main()
{
	let file: Vec<String> = aoc::read_file("2026", "03", WHICH_FILE);
	part1(&file);
	part2(&file);
}

fn part1(file: &[String])
{
	let mut answer: i64 = 0;

	let map: Vec<Vec<u8>> = file.iter().map(|x| x.bytes().collect()).collect();

	for y in 0..map.len() {
		for x in 0..map.len() {
			for n in 1..(map.len() - usize::max(y, x)) {
				if map[y][x] == b'#' && map[y + n][x] == b'#' && map[y][x + n] == b'#' && map[y + n][x + n] == b'#' {
					answer += 1;
				}
			}
		}
	}

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 1: {}", answer);
}

fn part2(file: &[String])
{
	let mut answer: i64 = 0;

	let map: Vec<Vec<u8>> = file.iter().map(|x| x.bytes().collect()).collect();

	for y in 0..map.len() {
		for x in 0..map.len() {
			for n in 1..(map.len() - usize::max(y, x)) {
				for r in 0..n {
					if map[y][x + r] == b'#'
						&& map[y + n - r][x] == b'#'
						&& map[y + r][x + n] == b'#'
						&& map[y + n][x + n - r] == b'#'
					{
						answer += 1;
					}
				}
			}
		}
	}
	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 2: {}", answer);
}

#[test]
fn test_part1_file1()
{
	let file: Vec<String> = aoc::read_file("2026", "03", aoc::WhichFile::Test(1));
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
	let file: Vec<String> = aoc::read_file("2026", "03", aoc::WhichFile::Test(1));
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
// 	let file: Vec<String> = aoc::read_file("2026", "03", aoc::WhichFile::Test(2));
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
// 	let file: Vec<String> = aoc::read_file("2026", "03", aoc::WhichFile::Test(2));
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
