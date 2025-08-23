pub struct Snake
{
	map_width: usize,
	map_height: usize,

	map: Vec<Vec<i32>>,

	fail: bool
}

impl Snake
{
	pub fn	new(map_width: usize, map_height: usize) -> Self
	{
		Snake
		{
			map_width: map_width,
			map_height: map_height,

			map: vec![vec![0; map_width]; map_height],

			fail: false
		}
	}

	fn	print_map(&self)
	{
		for k in 0..self.map_height
		{
			for i in 0..self.map_width {
				print!("[{}] ", self.map[k][i]);
			}
			print!("\n");
		}
	}

	pub fn	fail(&self) -> bool
	{
		return self.fail;
	}

	pub fn	routine(&mut self)
	{
		println!("Launching the game...");

		println!("Game map:");
		self.print_map();
	}
}
