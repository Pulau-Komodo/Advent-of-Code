use shared::{Grid, Offset, Point};

fn main() {
	shared::print_answers(3, &[get_answer_1, get_answer_2]);
}

fn get_answer_1(input: &str) -> u32 {
	let grid = Grid::from_str(input, |byte| byte == b'#');
	let mut count = 0;
	for point in grid
		.iter_with_points::<usize>()
		.filter_map(|(point, has_tree)| has_tree.then_some(point))
	{
		let horizontal_space = grid.width() - point.x;
		let vertical_space = grid.height() - point.y;
		for offset in 1..horizontal_space.min(vertical_space) {
			if [
				Offset::new(offset, 0),
				Offset::new(0, offset),
				Offset::new(offset, offset),
			]
			.into_iter()
			.map(|offset| point + offset)
			.all(|point| grid.get_point(point))
			{
				count += 1;
			}
		}
	}
	count
}

fn get_answer_2(input: &str) -> u32 {
	let grid = Grid::from_str(input, |byte| byte == b'#');
	let mut count = 0;
	for point in grid
		.iter_with_points::<isize>()
		.filter_map(|(point, has_tree)| has_tree.then_some(point))
	{
		for x in point.x + 1..grid.width() as isize {
			for y in point.y..grid.height() as isize {
				let second_corner = Point::new(x, y);
				let offset = second_corner - point;
				let flipped_offset = Offset::new(-offset.y, offset.x);
				let third_corner = point + flipped_offset;
				let fourth_corner = second_corner + flipped_offset;
				if [second_corner, third_corner, fourth_corner]
					.into_iter()
					.all(|corner| {
						(0..grid.width() as isize).contains(&corner.x)
							&& (0..grid.height() as isize).contains(&corner.y)
							&& grid.get_point(Point::<usize>::new(
								corner.x as usize,
								corner.y as usize,
							))
					}) {
					count += 1;
				}
			}
		}
	}
	count
}
