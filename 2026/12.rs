#![allow(clippy::needless_return)]
#![allow(clippy::type_complexity)]

use std::{
	cmp::Reverse,
	collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

const WHICH_FILE: aoc::WhichFile = aoc::WhichFile::Test(1);

const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

struct AnswerPt1
{
	answer: usize,
	context: Context,
}

impl std::fmt::Display for AnswerPt1
{
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
	{
		return write!(f, "{}", self.answer);
	}
}

struct AnswerPt2
{
	answer: i64,
}

impl std::fmt::Display for AnswerPt2
{
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
	{
		return write!(f, "{}", self.answer);
	}
}

struct Context {}

#[derive(Debug, Clone)]
struct Connection
{
	pub s: (usize, usize),
	pub e: (usize, usize),
	pub len: usize,
}

struct Parsed
{
	pub maps: Vec<(u8, Vec<Vec<u8>>, Vec<Vec<u8>>)>,
}

impl Parsed
{
	fn parse(file: &[String]) -> Self
	{
		let mut maps: Vec<(u8, Vec<Vec<u8>>, Vec<Vec<u8>>)> = Vec::new();
		let mut parts = Vec::new();
		let mut start = 0;
		let mut i = 0;

		while i + 1 < file.len() {
			if file[i].is_empty() && file[i + 1].is_empty() {
				parts.push(&file[start..i]);
				i += 2;
				start = i;
			} else {
				i += 1;
			}
		}

		parts.push(&file[start..]);

		for p in parts {
			let mut x = p.split(|line| line.is_empty());
			let n: u8 = *x.next().unwrap()[0].as_bytes().get(6).unwrap();
			let m1: Vec<Vec<u8>> = x.next().unwrap().iter().map(|x| x.as_bytes().to_vec()).collect();
			let m2: Vec<Vec<u8>> = x.next().unwrap().iter().map(|x| x.as_bytes().to_vec()).collect();
			maps.push((n, m1, m2));
		}
		return Parsed { maps };
	}
}

fn main()
{
	let file: Vec<String> = aoc::read_file("2026", "12", WHICH_FILE);

	let start_time_parsed: std::time::Instant = std::time::Instant::now();
	let parsed: Parsed = Parsed::parse(&file);
	let time_elapsed_parsed = start_time_parsed.elapsed();
	println!("Time parsed: {:?}", time_elapsed_parsed);

	let start_time_pt1: std::time::Instant = std::time::Instant::now();
	let answer_pt1: AnswerPt1 = part1(&parsed);
	let time_elapsed_pt1 = start_time_pt1.elapsed();
	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("{}", answer_pt1);
	println!("Time part 1: {:?}", time_elapsed_pt1);

	let start_time_pt2: std::time::Instant = std::time::Instant::now();
	let answer_pt2: AnswerPt2 = part2(&parsed, answer_pt1.context);
	let time_elapsed_pt2 = start_time_pt2.elapsed();

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("{}", answer_pt2);
	println!("Time part 2: {:?}", time_elapsed_pt2);
}

fn part1(parsed: &Parsed) -> AnswerPt1
{
	let mut answer: usize = usize::MAX;

	let mut fastest_paths: HashMap<u8, Vec<Connection>> = HashMap::new();

	for (name, _, map) in &parsed.maps {
		let height: usize = map.len();
		let width: usize = map[0].len();

		let mut starts: Vec<(usize, usize)> = Vec::new();

		for (y, ma) in map.iter().enumerate() {
			for (x, m) in ma.iter().enumerate() {
				let on_border = y == 0 || y == height - 1 || x == 0 || x == width - 1;
				if on_border && *m == b'.' {
					starts.push((y, x));
				}
			}
		}

		let connections: Vec<Connection> = find_connections(map, &starts);

		fastest_paths.insert(*name, connections);
	}

	let mut size = parsed.maps[0].2.len();
	for i in 0..9 {
		for x in &fastest_paths[&b'T'] {
			if x.s.1 != 0 {
				continue;
			}
			if x.e.1 != size - 1 {
				continue;
			}
			answer = usize::min(answer, x.len);
		}
		println!("path: {}", answer);
		answer = usize::MAX;
		for f in &fastest_paths {
			println!("{}{}: {:?}", *f.0 as char, i, f.1);
		}
		println!();
		let mut n_fastest_paths: HashMap<u8, Vec<Connection>> = HashMap::new();

		for (name, map, _) in &parsed.maps {
			let height: usize = map.len();
			let width: usize = map[0].len();
			let mut starts: Vec<(usize, usize)> = Vec::new();
			for (y, ma) in map.iter().enumerate() {
				for (x, _) in ma.iter().enumerate() {
					if y == 0 || y == height - 1 || x == 0 || x == width - 1 {
						starts.push((y, x));
					}
				}
			}
			n_fastest_paths.insert(*name, find_all_connections(map, &fastest_paths, &starts, size));
		}
		size *= parsed.maps[0].1.len();
		fastest_paths = n_fastest_paths;
	}

	for x in &fastest_paths[&b'T'] {
		if x.s.1 != 0 {
			continue;
		}
		if x.e.1 != size - 1 {
			continue;
		}
		answer = usize::min(answer, x.len);
	}

	AnswerPt1 {
		answer,
		context: Context {},
	}
}

fn part2(_parsed: &Parsed, _context: Context) -> AnswerPt2
{
	let answer: i64 = 0;

	return AnswerPt2 { answer };
}

fn find_connections(map: &[Vec<u8>], starts: &[(usize, usize)]) -> Vec<Connection>
{
	let height = map.len();
	let width = map[0].len();

	let mut connections = Vec::new();

	for &start in starts {
		let mut visited = vec![vec![false; width]; height];
		let mut queue = VecDeque::new();

		visited[start.0][start.1] = true;
		queue.push_back((start.0, start.1, 0usize));

		while let Some((y, x, dist)) = queue.pop_front() {
			if (y, x) != start && starts.contains(&(y, x)) {
				connections.push(Connection {
					s: start,
					e: (y, x),
					len: dist,
				});
			}

			for (dy, dx) in DIRECTIONS {
				let ny = y as isize + dy;
				let nx = x as isize + dx;

				if ny < 0 || nx < 0 {
					continue;
				}

				let (ny, nx) = (ny as usize, nx as usize);

				if ny >= height || nx >= width {
					continue;
				}

				if map[ny][nx] == b'#' || visited[ny][nx] {
					continue;
				}

				visited[ny][nx] = true;
				queue.push_back((ny, nx, dist + 1));
			}
		}
	}

	return connections;
}

fn find_all_connections(
	map: &[Vec<u8>],
	fastest_paths: &HashMap<u8, Vec<Connection>>,
	starts: &[(usize, usize)],
	size: usize,
) -> Vec<Connection>
{
	let height = map.len();
	let width = map[0].len();
	let total_h = height * size;
	let total_w = width * size;

	let on_edge = |gy: usize, gx: usize| gy == 0 || gx == 0 || gy == total_h - 1 || gx == total_w - 1;

	let mut by_start: HashMap<(u8, (usize, usize)), Vec<Connection>> = HashMap::new();
	for (name, conns) in fastest_paths {
		for c in conns {
			by_start.entry((*name, c.s)).or_default().push(c.clone());
		}
	}

	let mut best: HashMap<((usize, usize), (usize, usize)), usize> = HashMap::new();

	for &(cy, cx) in starts {
		let name = map[cy][cx];
		let Some(conns) = fastest_paths.get(&name) else {
			continue;
		};
		let sources: HashSet<(usize, usize)> = conns.iter().map(|c| c.s).collect();

		for p in sources {
			let gs = (cy * size + p.0, cx * size + p.1);
			if !on_edge(gs.0, gs.1) {
				continue;
			}

			let mut dist: HashMap<(usize, usize, usize, usize), usize> = HashMap::new();
			let mut heap: BinaryHeap<Reverse<(usize, usize, usize, usize, usize)>> = BinaryHeap::new();

			dist.insert((cy, cx, p.0, p.1), 0);
			heap.push(Reverse((0usize, cy, cx, p.0, p.1)));

			while let Some(Reverse((d, y, x, py, px))) = heap.pop() {
				if d > *dist.get(&(y, x, py, px)).unwrap_or(&usize::MAX) {
					continue;
				}

				let tile: u8 = map[y][x];

				let mut exits: Vec<((usize, usize), usize)> = vec![((py, px), 0)];
				if let Some(cs) = by_start.get(&(tile, (py, px))) {
					for c in cs {
						exits.push((c.e, c.len));
					}
				}

				for (q, l) in exits {
					let nd = d + l;
					let g = (y * size + q.0, x * size + q.1);

					if g != gs && on_edge(g.0, g.1) {
						let e = best.entry((gs, g)).or_insert(usize::MAX);
						if nd < *e {
							*e = nd;
						}
					}

					let mut next: Vec<(usize, usize, (usize, usize))> = Vec::new();
					if q.0 == 0 && y > 0 {
						next.push((y - 1, x, (size - 1, q.1)));
					}
					if q.0 == size - 1 && y + 1 < height {
						next.push((y + 1, x, (0, q.1)));
					}
					if q.1 == 0 && x > 0 {
						next.push((y, x - 1, (q.0, size - 1)));
					}
					if q.1 == size - 1 && x + 1 < width {
						next.push((y, x + 1, (q.0, 0)));
					}

					for (ny, nx, np) in next {
						let key = (ny, nx, np.0, np.1);
						let nd2 = nd + 1;
						if nd2 < *dist.get(&key).unwrap_or(&usize::MAX) {
							dist.insert(key, nd2);
							heap.push(Reverse((nd2, ny, nx, np.0, np.1)));
						}
					}
				}
			}
		}
	}

	return best.into_iter().map(|((s, e), len)| Connection { s, e, len }).collect();
}
