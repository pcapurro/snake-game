use std::env;
use std::process;

mod help;
mod snake;

const MAX: usize = 21;
const MIN: usize = 7;

fn	get_argument(arg: &str) -> usize
{
	match arg.parse()
	{
		Ok(n) => n,
		Err(_) => 
		{
			eprintln!("Usage: snake-game [map width] [map height]");
			eprintln!("Type 'snake-game --help' for more information.");

			process::exit(2);
		}
	}
}

fn	main()
{
	let argv: Vec<String> = env::args().collect();

	if argv.len() <= 1 || argv.len() > 3
	{
		eprintln!("Usage: snake-game [map width] [map height]");
		eprintln!("Type 'snake-game --help' for more information.");

		process::exit(1);
	}
	else
	{
		if argv.len() == 2
			&& (argv[1] == "--help" || argv[1] == "-h")
		{
			help::help();
			process::exit(0);
		}

		let	map_width: usize = get_argument(&argv[1]);
		let	map_height: usize = get_argument(&argv[2]);

		if map_width > MAX || map_height > MAX 
			|| map_width < MIN || map_height < MIN
			|| map_width != map_height
		{
			eprintln!("Error! Invalid map dimensions (min: {}, max: {})", MIN, MAX);
			eprintln!("Note: both values must be the same.");

			process::exit(1);
		}

		let mut snake = snake::Snake::new(map_width, map_height);

		snake.routine();

		if snake.fail() == true {
			process::exit(1);
		}
	}
}
