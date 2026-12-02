use std::collections::{BinaryHeap, HashMap};

fn main()
{
	let f = std::fs::read_to_string("./2026/txt/01.txt")
		.unwrap()
		.split('\n')
		.filter(|x| !x.is_empty())
		.map(|x| x.parse::<usize>().unwrap())
		.fold(HashMap::new(), |mut v, n| {
			*v.entry(n).or_insert(0) += 1;
			v
		})
		.into_iter()
		.map(|(i, x)| (x, i))
		.collect::<BinaryHeap<_>>()
		.into_sorted_vec();
	println!(
		"Part 1: {}\nPart 2: {}",
		f.iter().rev().take(3).map(|(_, x)| *x).product::<usize>(),
		f.iter()
			.filter(|(_, x)| *x != 3)
			.take(3)
			.map(|(_, x)| *x)
			.product::<usize>()
	);
}
