use std::collections::{HashMap, HashSet};

#[cfg(test)]
use aoc::println;

// 18360,1491

const WHICH_FILE: aoc::WhichFile = aoc::WhichFile::Main;

#[derive(Debug, Clone, Copy)]
enum Instr<'s>
{
	Known(i64, i64),
	Shift(i64, i64, &'s str),
	Between(&'s str, &'s str),
}

fn main()
{
	let file: Vec<String> = aoc::read_file("2026", "07", WHICH_FILE);
	let mut input: HashMap<&str, Vec<Instr>> = HashMap::new();

	for f in &file {
		let mut x = f.split(' ');
		let id = x.next().unwrap();
		let _ = x.next().unwrap(); // is
		match x.next().unwrap() {
			"between" => {
				let id_a = x.next().unwrap();
				let _ = x.next();
				let id_b = x.next().unwrap();
				input.entry(id).or_default().push(Instr::Between(id_a, id_b));
			}
			"at" => {
				let cord = x.next().unwrap();
				let (y, x) = cord.split_once(',').unwrap();
				input
					.entry(id)
					.or_default()
					.push(Instr::Known(y.parse().unwrap(), x.parse().unwrap()));
			}
			offset => {
				let _ = x.next();
				let from_id = x.next().unwrap();
				let (y, x) = offset.split_once(',').unwrap();

				input
					.entry(id)
					.or_default()
					.push(Instr::Shift(y.parse().unwrap(), x.parse().unwrap(), from_id));
			}
		}
	}

	let input: Vec<(&str, Instr)> = input
		.iter()
		.flat_map(|(id, instrs)| instrs.iter().map(|x| (*id, *x)))
		.collect();

	let cords = solve(&input);

	let answer1 = cords.get("SHOVEL").unwrap();
	let answer2 = cords.get("X").unwrap();

	aoc::WhichFile::warn_on_test(&WHICH_FILE);
	println!("Part 1: {},{}", answer1.0 as i64, answer1.1 as i64);
	println!("Part 2: {},{}", answer2.0 as i64, answer2.1 as i64);
}

fn solve<'s>(input: &'s [(&'s str, Instr)]) -> HashMap<&'s str, (f64, f64)>
{
	let (my, mx, variables) = build_matrices(&input);

	let my2 = gaussian(my);
	let mx2 = gaussian(mx);

	return reconstruct(&variables, &my2, &mx2);
}

fn build_matrices<'s>(input: &'s [(&'s str, Instr)]) -> (Vec<Vec<f64>>, Vec<Vec<f64>>, HashMap<&'s str, usize>)
{
	let mut variables = HashMap::new();

	for (id, _) in input {
		let next = variables.len();
		variables.entry(*id).or_insert(next);
	}

	for (_, instr) in input {
		match instr {
			Instr::Shift(_, _, other) => {
				let next = variables.len();
				variables.entry(*other).or_insert(next);
			}
			Instr::Between(left, right) => {
				let next = variables.len();
				variables.entry(*left).or_insert(next);

				let next = variables.len();
				variables.entry(*right).or_insert(next);
			}
			_ => {}
		}
	}

	let n = variables.len();

	let mut my = Vec::new();
	let mut mx = Vec::new();

	for (id, instr) in input {
		let i = variables[id];

		let mut y = vec![0.0; n + 1];
		let mut x = vec![0.0; n + 1];

		match instr {
			Instr::Known(iy, ix) => {
				x[i] += 1.0;
				x[n] = *ix as f64;

				y[i] += 1.0;
				y[n] = *iy as f64;
			}

			Instr::Shift(iy, ix, other) => {
				let j = variables[other];

				x[i] += 1.0;
				x[j] -= 1.0;
				x[n] = *ix as f64;

				y[i] += 1.0;
				y[j] -= 1.0;
				y[n] = *iy as f64;
			}

			Instr::Between(left, right) => {
				let l = variables[left];
				let r = variables[right];

				x[i] += 1.0;
				x[l] -= 0.5;
				x[r] -= 0.5;

				y[i] += 1.0;
				y[l] -= 0.5;
				y[r] -= 0.5;
			}
		}

		my.push(y);
		mx.push(x);
	}

	(my, mx, variables)
}

fn gaussian(mut matrix: Vec<Vec<f64>>) -> Vec<f64>
{
	const EPS: f64 = 1e-9;

	let rows = matrix.len();

	if rows == 0 {
		panic!()
	}

	let cols = matrix[0].len();
	let vars = cols - 1;

	let mut pivot_row = 0;
	let mut pivot_cols = Vec::new();

	for col in 0..vars {
		if pivot_row >= rows {
			break;
		}

		let best = (pivot_row..rows).max_by(|&a, &b| matrix[a][col].abs().total_cmp(&matrix[b][col].abs()));

		let best = match best {
			Some(i) if matrix[i][col].abs() > EPS => i,
			_ => continue,
		};

		matrix.swap(pivot_row, best);

		let pivot = matrix[pivot_row][col];

		matrix[pivot_row]
			.iter_mut()
			.take(cols)
			.skip(col)
			.for_each(|a| *a /= pivot);

		for r in 0..rows {
			if r == pivot_row {
				continue;
			}

			let factor = matrix[r][col];

			for j in col..cols {
				matrix[r][j] -= factor * matrix[pivot_row][j];
			}
		}

		pivot_cols.push(col);
		pivot_row += 1;
	}

	for row in &matrix {
		let all_zero = row[..vars].iter().all(|x| x.abs() < EPS);

		if all_zero && row[vars].abs() > EPS {
			panic!()
		}
	}

	let mut values = vec![0.0; vars];

	for (r, &col) in pivot_cols.iter().enumerate() {
		values[col] = matrix[r][vars];
	}

	return values;
}

fn reconstruct<'s>(
	variables: &HashMap<&'s str, usize>,
	solution_y: &[f64],
	solution_x: &[f64],
) -> HashMap<&'s str, (f64, f64)>
{
	variables
		.iter()
		.map(|(&id, &i)| (id, (solution_y[i], solution_x[i])))
		.collect()
}
