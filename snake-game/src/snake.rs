// Équivalent d'une structure en C/C++
// Même nom que la classe ci-dessous : la structure sert uniquement à définir les variables membres
pub struct Snake
{
	map_width: usize,
	map_height: usize,

	// i32 est un équivalent de int mais sur 32 bits
	map: Vec<Vec<i32>>,

	fail: bool
}

// Équivalent d'une class en C++
// Même nom que la structure ci-dessus : la classe sert uniquement à définir les méthodes membres
impl Snake
{
	// Constructeur retournant une instance de type Snake (la structure, pas l'impl)
	// Contrairement au C++, il n'est pas nécessaire que le constructeur porte le nom de la classe
	// Ici, new a été choisi comme nom par convention de nommage seulement
	pub fn	new(map_width: usize, map_height: usize) -> Self
	{
		// Instanciation d'une structure Snake
		// Automatiquement retourné par la méthode car absence de ';' après '}'
		Snake
		{
			map_width: map_width,
			map_height: map_height,

			// Création d'un vecteur de vecteurs (équivalent de std::vector en C++)
			// vec![vec![0; map_width]; map_height] créé un vecteur contenant {map_height} vecteurs
			// vec![0; map_width] créé un vecteur contenant {map_width} zéros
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

	// Mot clé 'mut' précisé si la méthode modifie le paramètre
	pub fn	routine(&mut self)
	{
		println!("Launching the game...");

		println!("Game map:");
		self.print_map();
	}
}
