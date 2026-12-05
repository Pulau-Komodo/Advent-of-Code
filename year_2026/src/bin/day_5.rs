use std::collections::HashSet;

use shared::{BreadthFirstPathfinder, count_digits};

fn main() {
	shared::print_answers(5, &[get_answer_1, get_answer_2]);
}

fn get_answer_1(input: &str) -> u32 {
	let operations = input
		.split(' ')
		.map(|line| Operation::from_bytes(line.as_bytes()))
		.collect::<Vec<_>>();

	let mut visited = HashSet::<u32>::from_iter([0]);
	let mut bfs = BreadthFirstPathfinder::new(
		vec![0],
		|num| operations.iter().map(move |op| op.perform(num)),
		|num| visited.insert(*num),
	);
	for _ in 0..3 {
		bfs.progress();
	}

	visited.into_iter().sum()
}

fn get_answer_2(input: &str) -> u32 {
	let operations = input
		.split(' ')
		.map(|line| Operation::from_bytes(line.as_bytes()))
		.collect::<Vec<_>>();

	let mut visited = HashSet::<u32>::from_iter([0]);
	let mut bfs = BreadthFirstPathfinder::new(
		vec![0],
		|num| {
			operations
				.iter()
				.map(move |op| op.perform(num))
				.filter(|num| count_digits(*num, 10) < 5)
		},
		|num| visited.insert(*num),
	);

	while bfs.progress() {}

	visited.into_iter().sum()
}

#[derive(Debug, Clone, Copy)]
enum Operation {
	Append(u8),
	Multiply(u8),
	Divide(u8),
	Replace { from: u8, to: u8 },
	Octalise,
	Backspace,
}

impl Operation {
	fn from_bytes(bytes: &[u8]) -> Self {
		match (bytes[1], bytes[2]) {
			(digit, b']') => Self::Append(digit - b'0'),
			(b'*', num) => Self::Multiply(num - b'0'),
			(b'/', num) => Self::Divide(num - b'0'),
			(digit, b'-') => Self::Replace {
				from: digit - b'0',
				to: bytes[4] - b'0',
			},
			(b'o', _) => Self::Octalise,
			(b'b', _) => Self::Backspace,
			_ => panic!("{bytes:?}"),
		}
	}
	fn perform(self, display: u32) -> u32 {
		match self {
			Self::Append(digit) => display * 10 + digit as u32,
			Self::Multiply(number) => display * number as u32,
			Self::Divide(number) => display / number as u32,
			Self::Replace { from, to } => replace(display, from, to),
			Self::Octalise => from_digits(into_digits(display, 8), 10),
			Self::Backspace => display / 10,
		}
	}
}

fn into_digits(mut num: u32, base: u32) -> Vec<u8> {
	if num == 0 {
		return vec![0];
	}
	let mut digits = Vec::new();
	while num > 0 {
		digits.push((num % base) as u8);
		num /= base;
	}
	digits.reverse();
	digits
}

fn from_digits(digits: Vec<u8>, base: u32) -> u32 {
	let mut num = 0;
	for digit in digits {
		num *= base;
		num += digit as u32;
	}
	num
}

fn replace(num: u32, from: u8, to: u8) -> u32 {
	let mut digits = into_digits(num, 10);
	digits.iter_mut().for_each(|digit| {
		if *digit == from {
			*digit = to
		}
	});
	from_digits(digits, 10)
}
