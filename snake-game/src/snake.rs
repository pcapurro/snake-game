// Désactiver le warning de compilation (à retirer)
#![allow(unused)]

// Équivalent de "using namespace []" en C++
use sfml::graphics::{RenderWindow, RenderTarget, Color};
use sfml::window::{Event, Key, Style};

// Équivalent d'une structure en C/C++
// Même nom que la classe ci-dessous : la structure sert uniquement à définir les variables membres
pub struct Snake
{
	map_width: usize,
	map_height: usize,

	// i32 est un équivalent de int mais sur 32 bits
	map: Vec<Vec<i32>>,

	win: bool,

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

			win: false,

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

	pub fn	is_win(&self) -> bool
	{
		// Inutile de préciser 'return' (et un ';') car c'est la dernière expression
		self.win
	}

	pub fn	is_failed(&self) -> bool
	{
		self.fail
	}

	// Mot clé 'mut' précisé si la méthode modifie le paramètre
	pub fn	routine(&mut self)
	{
		let mut window = RenderWindow::new
		(
			(self.map_width as u32 * 40, self.map_height as u32 * 40),
			"snake-game",
			Style::CLOSE,
			&Default::default(),
		);

		window.set_vertical_sync_enabled(false);

		while window.is_open() == true
		{
			loop
			{
				let event_opt = window.poll_event();
				
				if (event_opt.is_none() == true) {
					break;
				}

				let event = event_opt.unwrap();

				// Équivalent de switch() en C/C++
				match event
				{
					Event::Closed => window.close(),

					// Récupération de la touche pressée dans la variable code
					// '...' sert à ignorer les autres champs
					Event::KeyPressed { code, .. }
						if code == Key::Escape => {
							window.close();
						},
					
					// '_' correspond à tous les autres événements
					_ => {}
				}
			}

			window.clear(Color::BLACK);
			window.display();
		}
	}
}
