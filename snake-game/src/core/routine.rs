// Désactiver le warning de compilation (à retirer)
#![allow(unused)]

// Équivalent de "using namespace []" en C++
use sfml::graphics::{Color, RenderTarget, RenderWindow, Shape};
use sfml::graphics::{RectangleShape, Transformable, Font, Text};
use sfml::window::{Event, Key, Style};
use sfml::system::Vector2f;

use std::thread;
use std::time::Duration;

// Importation de tout le code de core/
use crate::core::*;

// Équivalent d'une class en C++
// Même nom que la structure ci-dessus : la classe sert uniquement à définir les méthodes membres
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
                    
                    Key::Left   => self.turn_left(),
                    Key::Right  => self.turn_right(),
                    Key::Up     => self.turn_up(),
                    Key::Down   => self.turn_down(),

                    _ => {}
                }
            }
			
			// '_' correspond à tous les autres événements
			_ => {}
		}
    }

    pub fn  draw_map(&mut self)
    {
        let mut rect = RectangleShape::new();

        rect.set_size(Vector2f::new((RATIO) as f32,(RATIO) as f32));

        for i in 0..self.map.len()
        {
            for k in 0..self.map[i].len()
            {
                let pos : usize = self.map[i][k];

                rect.set_fill_color
                (
                    match pos
                    {
                        APPLE => Color::RED,
                        HEAD => Color::rgb(95, 124, 0),

                        VOID => Color::rgb(0, 0, 0),
                        _ => Color::rgb(155, 202, 0),
                    }
                );

                rect.set_position(Vector2f::new((k * RATIO) as f32, (i * RATIO) as f32));
                self.get_window().draw(&rect);
            }
        }
    }

	// Mot clé 'mut' précisé si la méthode modifie le paramètre
	pub fn	routine(&mut self)
	{
        self.add_player();
        self.add_apple();

        // Boucle continuant tant que la fenêtre est ouverte
		while (self.get_window().is_open() == true
            && self.count_element(VOID) != 0)
		{
            thread::sleep(Duration::from_millis(150));

            // Boucle continuant jusqu'à ce que poll_event() retourne None
			loop
			{
				let event_opt = self.get_window().poll_event();
				
				if (event_opt.is_none() == true) {
					break;
				}

                self.sort(&event_opt.unwrap());
			}

            if (self.move_player() != SUCCESS) {
                println!("Game over.");
                return;
            }

            if (self.count_element(APPLE) < 1) {
                self.add_apple();
            }

			self.draw_map();
			self.get_window().display();
		}

        println!("You won the game! 🎉");
	}
}
