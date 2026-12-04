use std::convert::identity;

fn main() {
	shared::print_answers(2, &[get_answer_1, get_answer_2]);
}

fn get_answer_1(input: &str) -> u32 {
	let mut position = 0;
	for char in input.chars() {
		let target = match char {
			'r' => 0,
			'o' => 1,
			'y' => 2,
			'g' => 3,
			'b' => 4,
			'v' => 5,
			_ => continue,
		};
		let step = (target + 6 - position % 6) % 6;
		let step = if step == 0 { 6 } else { step };
		position += step;
	}
	position
}

fn get_answer_2(input: &str) -> u32 {
	let base_distance = input.trim().len() as u32 * 6;
	let letters = ['o', 'y', 'g', 'b', 'v', 'r'].map(|char| input.contains(char));
	let start = letters.iter().copied().position(identity).unwrap() as u32;
	let end = (letters.len() - letters.iter().copied().rev().position(identity).unwrap()) as u32;
	base_distance - end + start + 1
}
