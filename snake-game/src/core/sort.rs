// Importation de la définition de Snake exposée via mod.rs
use super::Snake;

// Équivalent de "using namespace []" en C++
use sfml::graphics::{RenderWindow, RenderTarget, Color};
use sfml::window::{Event, Key, Style};

impl Snake
{
    pub fn  sort(&mut self, event: &Event)
    {
		// Équivalent de switch() en C/C++
		match event
		{
			Event::Closed => self.get_window().close(),

			// Récupération de la touche pressée dans la variable code
			// '...' sert à ignorer les autres champs
			Event::KeyPressed { code, .. } => {
                match *code
                {
                    Key::Escape => self.get_window().close(),
                    
                    Key::Left   => self.move_left(),
                    Key::Right  => self.move_right(),
                    Key::Up     => self.move_up(),
                    Key::Down   => self.move_down(),

                    _ => {}
                }
            }
			
			// '_' correspond à tous les autres événements
			_ => {}
		}
    }
}
