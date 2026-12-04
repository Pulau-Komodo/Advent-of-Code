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
	let base_distance = input.trim().len() as i32 * 6;
	let letters = ['o', 'y', 'g', 'b', 'v'].map(|char| input.contains(char));
	let start = letters.iter().copied().position(identity).unwrap_or(5) as i32;
	(base_distance - 5 + start) as u32
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn part_2_examples() {
		assert_eq!(get_answer_2("vrvbvg"), 33);
		assert_eq!(get_answer_2("groovyyoyo"), 55);
		assert_eq!(get_answer_2("roygbvroygbvroygbv"), 103);
	}
	#[test]
	fn part_2_edge_cases() {
		assert_eq!(get_answer_2("rr"), 12);
		assert_eq!(get_answer_2("oo"), 7);
		assert_eq!(get_answer_2("yy"), 8);
		assert_eq!(get_answer_2("gg"), 9);
		assert_eq!(get_answer_2("bb"), 10);
		assert_eq!(get_answer_2("vv"), 11);
		assert_eq!(get_answer_2(""), 0);
	}
}
