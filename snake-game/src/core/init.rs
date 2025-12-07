// Désactiver le warning de compilation (à retirer)
#![allow(unused)]

// Équivalent de "using namespace []" en C++
use sfml::graphics::{RenderWindow, RenderTarget, Color};
use sfml::window::{Event, Key, Style};

// Importation de tout le code de core/
use crate::core::*;

// Équivalent d'une structure en C/C++
// Même nom que la classe ci-dessous : la structure sert uniquement à définir les variables membres
pub struct Snake
{
	pub map_width: usize,
	pub map_height: usize,

	// fenêtre SFML
	pub window: RenderWindow,

	// usize est un équivalent de int mais sur 32 bits
	pub map: Vec<Vec<usize>>,

	pub x: usize,
	pub y: usize,

	pub direction: usize,

	pub apples: usize,
	pub distance: usize,
	pub length: usize,

	pub win: bool,
	pub fail: bool
}

impl Snake
{
	// Constructeur retournant une instance de type Snake (la structure, pas l'impl)
	// Contrairement au C++, il n'est pas nécessaire que le constructeur porte le nom de la classe
	// Ici, new a été choisi comme nom par convention de nommage seulement
	pub fn	new(map_width: usize, map_height: usize) -> Self
	{
		let window = RenderWindow::new
		(
			((map_width * RATIO) as u32, (map_height * RATIO) as u32),
			"snake-game",
			Style::CLOSE,
			&Default::default(),
		);

		// Instanciation d'une structure Snake
		// Automatiquement retourné par la méthode car absence de ';' après '}'
		Snake
		{
			map_width: map_width,
			map_height: map_height,

			// Création d'un vecteur de vecteurs (équivalent de std::vector en C++)
			// vec![vec![0; map_width]; map_height] créé un vecteur contenant {map_height} vecteurs
			// vec![0; map_width] créé un vecteur contenant {map_width} zéros
			map: vec![vec![VOID; map_width]; map_height],

			x: 0,
			y: 0,

			direction: RIGHT,

			window: window,

			apples: 0,
			distance: 0,
			length: RATIO * 3,

			win: false,
			fail: false
		}
	}
}
