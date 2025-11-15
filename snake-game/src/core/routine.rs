// Désactiver le warning de compilation (à retirer)
#![allow(unused)]

// Équivalent de "using namespace []" en C++
use sfml::graphics::{RenderWindow, RenderTarget, Color};
use sfml::window::{Event, Key, Style};

// Importation de la définition de Snake exposée via mod.rs
use super::Snake;

// Équivalent d'une class en C++
// Même nom que la structure ci-dessus : la classe sert uniquement à définir les méthodes membres
impl Snake
{
	// Mot clé 'mut' précisé si la méthode modifie le paramètre
	pub fn	routine(&mut self)
	{
		while self.get_window().is_open() == true
		{
			loop
			{
				let event_opt = self.get_window().poll_event();
				
				if (event_opt.is_none() == true) {
					break;
				}

				let event = event_opt.unwrap();

				// Équivalent de switch() en C/C++
				match event
				{
					Event::Closed => self.get_window().close(),

					// Récupération de la touche pressée dans la variable code
					// '...' sert à ignorer les autres champs
					Event::KeyPressed { code, .. }
						if code == Key::Escape => {
							self.get_window().close();
						},
					
					// '_' correspond à tous les autres événements
					_ => {}
				}
			}

			self.get_window().clear(Color::BLACK);
			self.get_window().display();
		}
	}
}
