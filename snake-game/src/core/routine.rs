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
        // Boucle continuant tant que la fenêtre est ouverte
		while self.get_window().is_open() == true
		{
            // Boucle continuant jusqu'à ce que poll_event() retourne None
			loop
			{
				let event_opt = self.get_window().poll_event();
				
				if (event_opt.is_none() == true) {
					break;
				}

                let event = event_opt.unwrap();

                self.sort(&event);

                // ...
			}

			self.get_window().clear(Color::BLACK);
			self.get_window().display();
		}
	}
}
