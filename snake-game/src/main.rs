// Désactiver le warning de compilation (à retirer)
#![allow(unused)]

// Importation de modules standards
// Pour les arguments du programme et les variables d'environnement
use std::env;
// Pour les fonctions liees au processus
use std::process;

// Inclusion de modules locaux (équivalent de #include ".cpp/.hpp")
// Ces fichiers doivent exister dans le meme dossier et être en .rs
mod help;
mod core;

// Importer la structure Snake définie dans core/
// 'crate' fait référence à la racine du projet
use crate::core::Snake;

// Déclaration de macros
// usize est un entier non signé (équivalent de size_t en C/C++)
const MAX: usize = 21;
const MIN: usize = 7;

// 'fn' pour fonction, le type de retour étant défini par '->' (comme en Python)
// Passage de l'argument en référence (le passage par copie n'existe pas en Rust, sauf avec .clone())
fn	get_argument(arg: &str) -> usize
{
	// Équivalent de switch() en C/C++
	match arg.parse::<usize>()
	{
		// Conversion en un entier à partir du paramètre arg
		Ok(n) => n,
		Err(_) => 
		{
			eprintln!("Usage: snake-game [map width] [map height]");
			eprintln!("Type 'snake-game --help' for more information.");

			process::exit(2);
		}
	}

	// n est renvoyée en cas de réussite car c'est la dernière expression évaluée par le match
}

fn	verify_args(argv: &Vec<String>)
{
	if argv.len() <= 2 || argv.len() > 3
	{
		// eprintln!() pour print sur la sortie d'erreur avec un saut de ligne
		eprintln!("Usage: snake-game [map width] [map height]");
		eprintln!("Type 'snake-game --help' for more information.");

		process::exit(1);
	}
	else
	{
		if argv.len() == 2
			&& (argv[1] == "--help" || argv[1] == "-h")
		{
			// help() du module help (help.rs)
			help::help();
			process::exit(0);
		}
	}
}

// Équivalent de main() en C/C++
fn	main()
{
	// env::args() retourne une reference sur argv[0]
	// .collect() retourne les arguments en Vec<String> (équivalent vector<string>)
	let argv: Vec<String> = env::args().collect();

	verify_args(&argv);

	// snake_case, norme en Rust
	let	map_width: usize = get_argument(&argv[1]);
	let	map_height: usize = get_argument(&argv[2]);

	if map_width > MAX || map_height > MAX 
		|| map_width < MIN || map_height < MIN
	{
		eprintln!("Error! Invalid map dimensions (min: {}, max: {})", MIN, MAX);
		eprintln!("Note: both values must be the same.");
		process::exit(1);
	}

	// Instanciation de la classe Snake depuis le module snake (snake.rs)
	// Déclaré mutable car les méthodes qui seront appellées modifieront l'instance (ex : routine())
	let mut snake = Snake::new(map_width, map_height);
	
	snake.routine();

	if snake.is_failed() == true {
		process::exit(1);
	}
	else
	{
		if snake.is_win() == true {
			println!("You won the game!");
		}
		else {
			println!("You lost the game!");
		}
	}
}
