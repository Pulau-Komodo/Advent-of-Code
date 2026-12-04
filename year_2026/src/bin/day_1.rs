use shared::{IteratorTopBy as _, SmallMap};

fn main() {
	shared::print_answers(1, &[get_answer_1, get_answer_2]);
}

fn get_answer_1(input: &str) -> u32 {
	let mut map = SmallMap::new();
	for line in input.lines() {
		*map.get_mut_or_insert(line, 0) += 1;
	}
	map.into_iter()
		.top_by::<3>(|a, b| a.1.cmp(&b.1))
		.into_iter()
		.map(|(num, _count)| num.parse::<u32>().unwrap())
		.product()
}

fn get_answer_2(input: &str) -> u32 {
		let mut map = SmallMap::new();
	for line in input.lines() {
		*map.get_mut_or_insert(line, 0) += 1;
	}
	map.into_iter()
		.top_by::<3>(|a, b| b.1.cmp(&a.1))
		.into_iter()
		.map(|(num, _count)| num.parse::<u32>().unwrap())
		.product()
}
