// Désactiver le warning de compilation (à retirer)
#![allow(unused)]

// Équivalent de "using namespace []" en C++
use sfml::graphics::{RenderWindow, RenderTarget, Color};

// Importation de la définition de Snake exposée via mod.rs
use super::Snake;

impl Snake
{
	pub fn	is_win(&self) -> bool
	{
		self.win
	}

	pub fn	is_failed(&self) -> bool
	{
		self.fail
	}

    pub fn  get_window(&mut self) -> &mut RenderWindow
    {
        // Inutile de préciser 'return' (et un ';') car c'est la dernière expression
        &mut self.window
    }
}
