#![allow(clippy::needless_return)]

use std::collections::{HashSet, VecDeque};
use std::ops::Range;

const WHICH_FILE: aoc::WhichFile = aoc::WhichFile::Main;

struct AnswerPt1
{
	answer: i64,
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
	answer: usize,
}

impl std::fmt::Display for AnswerPt2
{
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
	{
		return write!(f, "{}", self.answer);
	}
}

struct Context {}

#[derive(Debug, Copy, Clone)]
struct Instr
{
	code: Op,
	cond: Option<Cond>,
}

#[derive(Debug, Copy, Clone)]
enum Op
{
	Add(i64),
	Sub(i64),
}

#[derive(Debug, Copy, Clone)]
enum Cond
{
	Lt(i64),
	Gt(i64),
}

struct Parsed
{
	instrs: Vec<Instr>,
}

impl Parsed
{
	fn parse(file: &[String]) -> Self
	{
		let mut conds = Vec::new();
		for f in file {
			let mut tmp = f.split(' ').skip(2); // acc =
			let Some(x) = tmp.next() else { panic!() };
			let code: Op = if x == "acc" {
				let _ = tmp.next().unwrap(); // +
				Op::Add(tmp.next().unwrap().parse().unwrap())
			} else {
				tmp.next().unwrap(); // -
				tmp.next().unwrap(); // acc
				Op::Sub(x.parse().unwrap())
			};
			let Some(_) = tmp.next() else {
				conds.push(Instr { code, cond: None });
				continue;
			};
			tmp.next().unwrap(); // acc
			let Some(x) = tmp.next() else { panic!() };
			let cond = if x == "<" {
				Cond::Lt(tmp.next().unwrap().parse().unwrap())
			} else {
				Cond::Gt(tmp.next().unwrap().parse().unwrap())
			};
			conds.push(Instr { code, cond: Some(cond) });
		}
		return Parsed { instrs: conds };
	}
}

fn main()
{
	let file: Vec<String> = aoc::read_file("2026", "11", WHICH_FILE);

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
	let instrs: &[Instr] = &parsed.instrs;
	let mut acc: i64 = 2026;
	for ins in instrs {
		if let Some(cond) = ins.cond {
			match cond {
				Cond::Lt(num) => {
					if !(acc < num) {
						continue;
					}
				}
				Cond::Gt(num) => {
					if !(acc > num) {
						continue;
					}
				}
			}
		}
		match ins.code {
			Op::Add(num) => acc += num,
			Op::Sub(num) => acc = num - acc,
		}
	}

	return AnswerPt1 {
		answer: acc,
		context: Context {},
	};
}

fn part2(parsed: &Parsed, _context: Context) -> AnswerPt2
{
	let answer: usize = run_range(&parsed.instrs, 2026);

	return AnswerPt2 { answer };
}

fn run_range(instrs: &[Instr], end: i64) -> usize
{
	#[allow(clippy::single_range_in_vec_init)]
	let mut ranges = vec![end..end + 1];

	for ins in instrs.iter().rev() {
		let mut ranges_new = Vec::new();

		for range in ranges {
			let reversed = match ins.code {
				Op::Add(num) => (range.start - num)..(range.end - num),
				Op::Sub(num) => (num - range.end + 1)..(num - range.start + 1),
			};

			match ins.cond {
				Some(x @ (Cond::Lt(num) | Cond::Gt(num))) => {
					let lt = matches!(x, Cond::Lt(_));
					let (executed, _) = split_range(reversed, num, lt);
					let (_, skipped) = split_range(range, num, lt);

					ranges_new.extend(executed);
					ranges_new.extend(skipped);
				}
				None => ranges_new.push(reversed),
			}
		}

		ranges = merge_ranges(ranges_new);
	}

	ranges.iter().map(|r| (r.end - r.start) as usize).sum()
}

fn split_range(range: Range<i64>, num: i64, less_than: bool) -> (Option<Range<i64>>, Option<Range<i64>>)
{
	let boundary = if less_than { num } else { num + 1 };

	let (matching, non_matching) = if less_than {
		(
			range.start..range.end.min(boundary),
			range.start.max(boundary)..range.end,
		)
	} else {
		(
			range.start.max(boundary)..range.end,
			range.start..range.end.min(boundary),
		)
	};

	(
		(!matching.is_empty()).then_some(matching),
		(!non_matching.is_empty()).then_some(non_matching),
	)
}

fn merge_ranges(mut ranges: Vec<Range<i64>>) -> Vec<Range<i64>>
{
	ranges.sort_unstable_by_key(|r| r.start);

	let mut result: Vec<Range<i64>> = Vec::new();

	for range in ranges {
		if let Some(last) = result.last_mut()
			&& range.start <= last.end
		{
			last.end = last.end.max(range.end);
			continue;
		}

		result.push(range);
	}

	result
}
