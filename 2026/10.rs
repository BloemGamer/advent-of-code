use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

#[cfg(test)]
use aoc::println;

// to high 708523200
// 705196800

const WHICH_FILE: aoc::WhichFile = aoc::WhichFile::Main;

const DIRECTIONS: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

fn main()
{
	let file: Vec<String> = aoc::read_file("2026", "10", WHICH_FILE);
	part1(&file);
	part2(&file);
}

fn part1(file: &[String])
{
	let mut answer: usize = 1;

	let maps: Vec<Vec<Vec<u8>>> =
		file.iter()
			.map(|x| x.bytes().collect::<Vec<u8>>())
			.fold(vec![Vec::new()], |mut groups, item| {
				if item.is_empty() {
					groups.push(Vec::new());
				} else {
					groups.last_mut().unwrap().push(item);
				}
				groups
			});

	println!("{}", maps.len());

	for map in maps {
		for m in &map {
			println!("{}", m.iter().map(|x| *x as char).collect::<String>());
		}
		let mut region_answer = 0;
		let mut map = map.clone();
		let robots: Vec<(usize, usize)> = map
			.iter()
			.enumerate()
			.flat_map(|(y, a)| {
				a.iter()
					.enumerate()
					.filter(|(_, b)| **b == b'@')
					.map(move |(x, _)| (y, x))
			})
			.collect();

		'rloop: for r in robots {
			let mut queue: VecDeque<(usize, (usize, usize))> = VecDeque::new();
			queue.push_back((0, r));
			while let Some((n, (y, x))) = queue.pop_front() {
				if map[y][x] == b'S' {
					region_answer += n;
					continue 'rloop;
				}

				map[y][x] = b'*';

				for (dy, dx) in DIRECTIONS {
					let ny = ((y as isize) + dy) as usize;
					let nx = ((x as isize) + dx) as usize;

					if map.get(ny).is_some_and(|x| x.get(nx).is_some()) && (map[ny][nx] == b'S' || map[ny][nx] == b'.')
					{
						queue.push_back((n + 1, (ny, nx)));
					}
				}
			}
		}
		answer *= region_answer;
	}

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 1: {}", answer);
}

fn part2(file: &[String])
{
	let mut answer: usize = 1;

	let maps: Vec<Vec<Vec<u8>>> =
		file.iter()
			.map(|x| x.bytes().collect::<Vec<u8>>())
			.fold(vec![Vec::new()], |mut groups, item| {
				if item.is_empty() {
					groups.push(Vec::new());
				} else {
					groups.last_mut().unwrap().push(item);
				}
				groups
			});

	println!("{}", maps.len());

	for map in maps {
		for m in &map {
			println!("{}", m.iter().map(|x| *x as char).collect::<String>());
		}
		let robots: Vec<(usize, usize)> = map
			.iter()
			.enumerate()
			.flat_map(|(y, a)| {
				a.iter()
					.enumerate()
					.filter(|(_, b)| **b == b'@')
					.map(move |(x, _)| (y, x))
			})
			.collect();

		{
			let mut queue: BinaryHeap<(usize, std::cmp::Reverse<usize>, Vec<(usize, usize)>)> = BinaryHeap::new();
			let mut set: HashMap<Vec<(usize, usize)>, usize> = HashMap::new();
			queue.push((usize::MAX, std::cmp::Reverse(0), robots));
			let mut distance_map: Vec<Vec<usize>> =
				map.iter().map(|m| m.iter().map(|_| usize::MAX).collect()).collect();
			for (y, dm) in distance_map.iter_mut().enumerate() {
				for (x, m) in dm.iter_mut().enumerate() {
					*m = dist(&map, (y, x));
				}
			}

			while let Some((_, std::cmp::Reverse(n), rs)) = queue.pop() {
				if set.get(&rs).is_some_and(|&b| b < n) {
					continue;
				}
				if rs.iter().all(|&(y, x)| map[y][x] == b'S') {
					println!("{}", n);
					answer *= n;
					break;
				};

				for (dy, dx) in DIRECTIONS {
					let new_rs: Vec<(usize, usize)> = rs
						.iter()
						.map(|&(y, x)| {
							let ny = ((y as isize) + dy) as usize;
							let nx = ((x as isize) + dx) as usize;
							if map[ny][nx] == b'#' { (y, x) } else { (ny, nx) }
						})
						.collect();
					if rs == new_rs {
						continue;
					}
					// println!("{:?}", new_rs);
					if set.get(&new_rs).is_some_and(|&b| b <= n + 1) {
						continue;
					}
					set.insert(new_rs.clone(), n + 1);
					let priority: usize = usize::MAX
						- new_rs
							.iter()
							.map(|&(y, x)| distance_map[y][x] /* dist(&map, (y, x))*/)
							.max()
							.unwrap()
						- (n + 1);
					queue.push((priority, std::cmp::Reverse(n + 1), new_rs))
				}
			}
		}
	}

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 2: {}", answer);
}

fn dist(map: &[Vec<u8>], (y, x): (usize, usize)) -> usize
{
	// for m in map {
	// 	println!("{}", m.iter().map(|x| *x as char).collect::<String>())
	// }
	let mut map: Vec<_> = map.to_vec();
	let mut queue: VecDeque<(usize, (usize, usize))> = VecDeque::new();
	queue.push_back((0, (y, x)));
	while let Some((n, (y, x))) = queue.pop_front() {
		if map[y][x] == b'S' {
			return n;
		}

		map[y][x] = b'*';

		for (dy, dx) in DIRECTIONS {
			let ny = ((y as isize) + dy) as usize;
			let nx = ((x as isize) + dx) as usize;

			if map.get(ny).is_some_and(|x| x.get(nx).is_some())
				&& (map[ny][nx] == b'S' || map[ny][nx] == b'.' || map[ny][nx] == b'@')
			{
				queue.push_back((n + 1, (ny, nx)));
			}
		}
	}
	usize::MAX
}
