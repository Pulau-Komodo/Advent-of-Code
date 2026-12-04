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
	let mut locked = vec![b'?'; cost];
	for chunk in barcode.chunks(cost) {
		for (new_byte, locked_byte) in chunk.iter().zip(&mut locked) {
			match (new_byte, locked_byte) {
				(b'?', _) => continue,
				(a, b) if a == b => continue,
				(byte, locked @ b'?') => *locked = *byte,
				_ => return false,
			}
		}
	}
	true
}
