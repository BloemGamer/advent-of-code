#[cfg(test)]
use aoc::println;

const WHICH_FILE: aoc::WhichFile = aoc::WhichFile::Main;

fn main()
{
	let file: Vec<String> = aoc::read_file("2026", "04", WHICH_FILE);
	part1(&file);
	part2(&file);
}

fn part1(file: &[String])
{
	let mut answer: usize = 0;

	'blv: for l in file {
		let lv: Vec<u8> = l.bytes().map(cfi).collect();
		'bl: for n in 1..lv.len() {
			let mut v = vec![6u8; n];
			for f in lv.chunks(n) {
				if v_merge(&mut v, f).is_ok() {
					continue;
				}
				continue 'bl;
			}
			answer += n;
			continue 'blv;
		}
	}

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 1: {}", answer);
}

fn part2(file: &[String])
{
	let mut answer: usize = 0;

	let lv: Vec<u8> = file.iter().map(|x| x.bytes().map(cfi)).flatten().collect();
	'bl: for n in 1..lv.len() {
		let mut v = vec![6u8; n];
		for f in lv.chunks(n) {
			if v_merge(&mut v, f).is_ok() {
				continue;
			}
			continue 'bl;
		}
		answer = n;
		break;
	}

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 2: {}", answer);
}

fn v_merge(v: &mut [u8], f: &[u8]) -> Result<(), ()>
{
	for (i, &x) in f.iter().enumerate() {
		if x == 6 {
			continue;
		}
		if v[i] == 6 {
			v[i] = x;
			continue;
		}
		if v[i] != x {
			return Err(());
		}
	}
	return Ok(());
}

fn v_new(lv: &[u8], n: usize) -> Vec<u8>
{
	return lv.iter().take(n).map(|&c| if c == 6 { 0 } else { c }).collect();
}

fn cfi(n: u8) -> u8
{
	return match n {
		b'r' => 0,
		b'o' => 1,
		b'y' => 2,
		b'g' => 3,
		b'b' => 4,
		b'v' => 5,
		b'?' => 6,
		_ => unreachable!(),
	};
}
