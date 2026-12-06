use std::collections::{HashMap, HashSet, VecDeque};

#[cfg(test)]
use aoc::println;

const WHICH_FILE: aoc::WhichFile = aoc::WhichFile::Main;
const KNOWN_INDEX: &[(usize, usize)] = if matches!(WHICH_FILE, aoc::WhichFile::Main) {
	&[(47, 30), (29, 59), (56, 35)]
} else {
	&[(11, 20), (10, 22), (12, 20)]
};
const FIND: u64 = if matches!(WHICH_FILE, aoc::WhichFile::Main) {
	2026
} else {
	7
};

fn main()
{
	let file: Vec<String> = aoc::read_file("2026", "06", WHICH_FILE);
	part1(&file);
	part2(&file);
}

fn part1(file: &[String])
{
	let mut connections: HashMap<u64, Vec<u64>> = HashMap::new();

	for l in file {
		let (i, c) = l.split_once('-').unwrap();
		let i: u64 = i.parse().unwrap();
		let c: Vec<u64> = c.split(',').map(|x| x.parse().unwrap()).collect();
		for con in &c {
			connections.entry(*con).or_default().push(i);
		}
		connections.entry(i).or_default().extend(c);
	}

	let mut queue = VecDeque::new();
	let mut visited: Vec<bool> = vec![false; *connections.iter().max().unwrap().0 as usize + 1];
	for (i, c) in &connections {
		if c.len() == 2 {
			queue.push_back(*i);
		}
	}
	let mut last_visited = 0;
	while let Some(i) = queue.pop_front() {
		if visited[i as usize] {
			continue;
		}
		visited[i as usize] = true;
		last_visited = i;
		for c in &connections[&i] {
			queue.push_back(*c);
		}
	}

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 1: {}", last_visited);
}

fn part2(file: &[String])
{
	let mut connections: HashMap<u64, Vec<u64>> = HashMap::new();

	for l in file {
		let (i, c) = l.split_once('-').unwrap();
		let i: u64 = i.parse().unwrap();
		let c: Vec<u64> = c.split(',').map(|x| x.parse().unwrap()).collect();
		for con in &c {
			connections.entry(*con).or_default().push(i);
		}
		connections.entry(i).or_default().extend(c);
	}

	let mut queue = VecDeque::new();
	let mut visited: Vec<bool> = vec![false; *connections.iter().max().unwrap().0 as usize + 1];
	for (i, c) in &connections {
		if c.len() == 2 {
			queue.push_back(*i);
		}
	}
	let mut middle = 0;
	while let Some(i) = queue.pop_front() {
		if visited[i as usize] {
			continue;
		}
		visited[i as usize] = true;
		middle = i;
		for c in &connections[&i] {
			queue.push_back(*c);
		}
	}

	let size = (connections.len() as f64).sqrt().ceil() as usize;
	let mut map: Vec<Vec<HashSet<u64>>> = vec![vec![HashSet::new(); size]; size];
	{
		let all: HashSet<u64> = connections.iter().map(|x| *x.0).collect();
		for ma in &mut map {
			for m in ma {
				*m = all.clone();
			}
		}
	}
	let size_middle = size / 2;
	map[size_middle][size_middle] = HashSet::from([middle]);
	map[size_middle + 1][size_middle] = HashSet::from([connections[&middle][0]]);
	map[size_middle - 1][size_middle] = HashSet::from([connections[&middle][1]]);
	map[size_middle][size_middle + 1] = HashSet::from([connections[&middle][2]]);
	map[size_middle][size_middle - 1] = HashSet::from([connections[&middle][3]]);

	let mut visited: Vec<bool> = vec![false; *connections.iter().max().unwrap().0 as usize + 1];
	let mut changed_queue: VecDeque<(usize, usize)> = VecDeque::from([
		(size_middle, size_middle),
		(size_middle + 1, size_middle),
		(size_middle - 1, size_middle),
		(size_middle, size_middle + 1),
		(size_middle, size_middle - 1),
	]);
	while let Some((y, x)) = changed_queue.pop_front() {
		if map[y][x].len() == 1 {
			let Some(&i) = map[y][x].iter().next() else {
				unreachable!();
			};
			for m in &mut map {
				for t in m {
					if t.len() != 1 {
						t.remove(&i);
					}
				}
			}
			visited[i as usize] = true;
			if y + 1 < size {
				let t = &mut map[y + 1][x];
				if t.len() != 1 {
					t.retain(|v| connections[&i].contains(v));
					t.retain(|v| !visited[*v as usize]);
					changed_queue.push_back((y + 1, x));
				}
			}
			if y > 0 {
				let t = &mut map[y - 1][x];
				if t.len() != 1 {
					t.retain(|v| connections[&i].contains(v));
					t.retain(|v| !visited[*v as usize]);
					changed_queue.push_back((y - 1, x));
				}
			}
			if x + 1 < size {
				let t = &mut map[y][x + 1];
				if t.len() != 1 {
					t.retain(|v| connections[&i].contains(v));
					t.retain(|v| !visited[*v as usize]);
					changed_queue.push_back((y, x + 1));
				}
			}
			if x > 0 {
				let t = &mut map[y][x - 1];
				if t.len() != 1 {
					t.retain(|v| connections[&i].contains(v));
					t.retain(|v| !visited[*v as usize]);
					changed_queue.push_back((y, x - 1));
				}
			}
		}
	}

	let new_map: Vec<Vec<_>> = map
		.into_iter()
		.map(|x| {
			x.into_iter()
				.map(|y| {
					assert_eq!(y.len(), 1);
					return y.into_iter().next().unwrap();
				})
				.collect()
		})
		.collect();

	let mut idx_1: (usize, usize) = (0, 0);
	let mut idx_2: (usize, usize) = (0, 0);
	let mut idx_3: (usize, usize) = (0, 0);
	let mut idx_find: (usize, usize) = (0, 0);

	for (y, m) in new_map.iter().enumerate() {
		for (x, n) in m.iter().enumerate() {
			if *n == 1 {
				idx_1 = (y, x)
			};
			if *n == 2 {
				idx_2 = (y, x)
			};
			if *n == 3 {
				idx_3 = (y, x)
			};
			if *n == FIND {
				idx_find = (y, x);
			}
		}
	}

	let transformations: [fn(isize, isize) -> (isize, isize); 8] = [
		|y, x| (y, x),
		|y, x| (x, -y),
		|y, x| (-y, -x),
		|y, x| (-x, y),
		|y, x| (y, -x),
		|y, x| (-y, x),
		|y, x| (x, y),
		|y, x| (-x, -y),
	];

	let mut answer = (0, 0);

	for transform in transformations {
		let (ty1, tx1) = transform(idx_1.0 as isize, idx_1.1 as isize);
		let (ty2, tx2) = transform(idx_2.0 as isize, idx_2.1 as isize);
		let (ty3, tx3) = transform(idx_3.0 as isize, idx_3.1 as isize);

		let dy = KNOWN_INDEX[0].0 as isize - ty1;
		let dx = KNOWN_INDEX[0].1 as isize - tx1;

		if ty2 + dy == KNOWN_INDEX[1].0 as isize
			&& tx2 + dx == KNOWN_INDEX[1].1 as isize
			&& ty3 + dy == KNOWN_INDEX[2].0 as isize
			&& tx3 + dx == KNOWN_INDEX[2].1 as isize
		{
			let (fy, fx) = transform(idx_find.0 as isize, idx_find.1 as isize);
			answer = (fy + dy, fx + dx);
			break;
		}
	}

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 2: {},{}", answer.0, answer.1);
}
