#[cfg(test)]
use aoc::println;

use std::collections::{HashMap, HashSet};

const WHICH_FILE: aoc::WhichFile = aoc::WhichFile::Test(1);

const UP: u8 = 0b0001;
const RIGHT: u8 = 0b0010;
const DOWN: u8 = 0b0100;
const LEFT: u8 = 0b1000;

const PIPES: [(u8, u8); 6] = [
	(b'|', UP | DOWN),
	(b'-', LEFT | RIGHT),
	(b'L', UP | RIGHT),
	(b'J', UP | LEFT),
	(b'7', DOWN | LEFT),
	(b'F', DOWN | RIGHT),
];

fn main()
{
	let file: Vec<String> = aoc::read_file("2026", "09", WHICH_FILE);
	part1(&file);
	part2(&file);
}

fn part1(file: &[String])
{
	let mut map: Vec<Vec<u8>> = file.iter().map(|x| x.bytes().collect()).collect();

	let mut changed: bool = true;
	while changed {
		changed = false;
		for y in 0..map.len() {
			for x in 0..map[0].len() {
				if map[y][x] != b'.' {
					continue;
				}
				let possible = get_possible_connections(&map, y, x);

				if let Some(pipe) = find_unique_pipe(possible) {
					map[y][x] = pipe;
					changed = true;
				}
			}
		}
	}

	for m in &map {
		for c in m {
			print!("{}", *c as char);
		}
		println!()
	}

	let mut answer = 0;
	for (y, m) in map.iter().enumerate() {
		for (x, c) in m.iter().enumerate() {
			answer += (1 + x * 1000 + y)
				* match c {
					b'.' => 0,
					b'#' => 0,
					b'|' => 2,
					b'-' => 3,
					b'F' => 5,
					b'7' => 7,
					b'L' => 11,
					b'J' => 13,
					_ => unreachable!(),
				}
		}
	}

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 1: {}", answer);
}

fn part2(file: &[String])
{
	let mut map: Vec<Vec<u8>> = file.iter().map(|x| x.bytes().collect()).collect();

	let mut changed: bool = true;
	while changed {
		changed = false;
		for y in 0..map.len() {
			for x in 0..map[0].len() {
				if map[y][x] != b'.' {
					continue;
				}
				let possible = get_possible_connections(&map, y, x);

				if let Some(pipe) = find_unique_pipe(possible) {
					map[y][x] = pipe;
					changed = true;
				}
			}
		}
	}

	let mut g: HashMap<(usize, usize), HashSet<(usize, usize)>> = HashMap::new();
	for (y, ma) in map.iter().enumerate() {
		for (x, m) in ma.iter().enumerate() {
			let conn = match *m {
				b'.' => 0xF,
				b'#' => 0,
				c => pipe_connections(c),
			};
			let set = dirs(y, x)
				.into_iter()
				.filter(|(d, _)| conn & d != 0)
				.map(|(_, q)| q)
				.collect();
			g.insert((y, x), set);
		}
	}

	let mut prev: HashMap<(usize, usize), HashSet<(usize, usize)>> = HashMap::new();
	while prev != g {
		prev = g.clone();

		let keys: Vec<(usize, usize)> = (0..map.len())
			.flat_map(|y| (0..map[0].len()).map(move |x| (y, x)))
			.collect();
		for p in keys {
			if g[&p].len() == 2 {
				continue;
			}

			let mutual: HashSet<(usize, usize)> = g[&p]
				.iter()
				.copied()
				.filter(|q| g.get(q).is_some_and(|s| s.contains(&p)))
				.collect();
			g.insert(p, mutual);

			let done: HashSet<(usize, usize)> = g[&p].iter().copied().filter(|q| g[q].len() == 2).collect();

			if done.len() == 2 {
				g.insert(p, done);
			} else if done.len() == 1 {
				let mut a = p;
				let mut b = *done.iter().next().unwrap();
				while g[&b].len() == 2 {
					let next = *g[&b].iter().find(|&&q| q != a).unwrap();
					a = b;
					b = next;
				}
				g.get_mut(&p).unwrap().remove(&b);
			}
		}
	}

	let mut answer = 0;
	let mut new_map = map.clone();
	for (&(y, x), s) in &g {
		let mask = dirs(y, x)
			.into_iter()
			.filter(|(_, q)| s.contains(q))
			.fold(0, |m, (d, _)| m | d);

		if let Some((pipe, _)) = PIPES.iter().find(|(_, m)| *m == mask) {
			new_map[y][x] = *pipe;
			answer += (1 + x * 1000 + y)
				* match pipe {
					b'|' => 2,
					b'-' => 3,
					b'F' => 5,
					b'7' => 7,
					b'L' => 11,
					b'J' => 13,
					_ => unreachable!(),
				};
		}
	}
	println!(". = {}", new_map.iter().flatten().filter(|x| **x == b'.').count());

	let mut changed: bool = true;
	while changed {
		changed = false;
		for y in 0..new_map.len() {
			for x in 0..new_map[0].len() {
				if new_map[y][x] != b'.' {
					continue;
				}
				let possible = get_possible_connections(&new_map, y, x);

				if let Some(pipe) = find_unique_pipe(possible) {
					new_map[y][x] = pipe;
					changed = true;
				}
			}
		}
	}

	let mut answer: usize = 0;
	for (y, m) in new_map.iter().enumerate() {
		for (x, c) in m.iter().enumerate() {
			answer += (1 + x * 1000 + y)
				* match c {
					b'.' => 0,
					b'#' => 0,
					b'|' => 2,
					b'-' => 3,
					b'F' => 5,
					b'7' => 7,
					b'L' => 11,
					b'J' => 13,
					_ => unreachable!(),
				}
		}
	}

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 2: {}", answer);
}

fn get_possible_connections(map: &[Vec<u8>], y: usize, x: usize) -> [u8; 4]
{
	let mut result = [0; 4];

	let neighbors = [
		y.checked_sub(1).map(|ny| (ny, x)),
		Some((y, x + 1)).filter(|&(_, nx)| nx < map[y].len()),
		(y + 1 < map.len()).then_some((y + 1, x)),
		x.checked_sub(1).map(|nx| (y, nx)),
	];

	for (direction, neighbor) in neighbors.iter().enumerate() {
		if let Some((ny, nx)) = neighbor {
			let connections = pipe_connections(map[*ny][*nx]);

			let opposite = [DOWN, LEFT, UP, RIGHT][direction];

			result[direction] = if connections & opposite != 0 {
				2 // yes
			} else if map[*ny][*nx] == b'.' {
				1 // maybe
			} else {
				0 // No
			};
		}
	}

	return result;
}
fn find_unique_pipe(possible: [u8; 4]) -> Option<u8>
{
	let mut found = None;

	for (pipe, connections) in PIPES {
		let mut valid = true;

		for (i, &d) in possible.iter().enumerate() {
			let required = connections & (1 << i) != 0;

			if required && d == 0 {
				valid = false;
				break;
			}

			if !required && d == 2 {
				valid = false;
				break;
			}
		}

		if valid {
			if found.is_some() {
				return None;
			}

			found = Some(pipe);
		}
	}

	return found;
}

fn pipe_connections(c: u8) -> u8
{
	PIPES
		.iter()
		.find(|(pipe, _)| *pipe == c)
		.map(|(_, connections)| *connections)
		.unwrap_or(0)
}

const fn dirs(y: usize, x: usize) -> [(u8, (usize, usize)); 4]
{
	[
		(UP, (y.wrapping_sub(1), x)),
		(RIGHT, (y, x + 1)),
		(DOWN, (y + 1, x)),
		(LEFT, (y, x.wrapping_sub(1))),
	]
}
