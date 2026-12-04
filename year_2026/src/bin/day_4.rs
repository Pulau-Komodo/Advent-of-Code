fn main() {
	shared::print_answers(4, &[get_answer_1, get_answer_2]);
}

fn get_answer_1(input: &str) -> u32 {
	input.lines().map(str::as_bytes).map(barcode_cost).sum()
}

fn get_answer_2(input: &str) -> u32 {
	let barcode = input
		.bytes()
		.filter(|byte| *byte != b'\n')
		.collect::<Vec<_>>();
	barcode_cost(&barcode)
}

fn barcode_cost(barcode: &[u8]) -> u32 {
	for cost in 1..barcode.len() {
		if test_cost(barcode, cost) {
			return cost as u32;
		}
	}
	barcode.len() as u32
}

fn test_cost(barcode: &[u8], cost: usize) -> bool {
	for place_in_chunk in 0..cost {
		let mut byte = None::<u8>;
		for new_byte in barcode.iter().skip(place_in_chunk).step_by(cost).copied() {
			match (byte, new_byte) {
				(_, b'?') => continue,
				(Some(a), b) if a == b => continue,
				(None, b) => byte = Some(b),
				_ => return false,
			}
		}
	}
	true
}
