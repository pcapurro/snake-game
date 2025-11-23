// Désactiver le warning de compilation (à retirer)
#![allow(unused)]

use rand::Rng;
// Équivalent de "using namespace []" en C++
use sfml::{graphics::{Color, RenderTarget, RenderWindow}, system::Vector2f};

// Importation de tout le code de core/
use crate::core::*;

impl Snake
{
    pub fn  get_window(&mut self) -> &mut RenderWindow
    {
        // Inutile de préciser 'return' (et un ';') car c'est la dernière expression
        &mut self.window
    }

	// Génère un nombre entre 0 compris et range compris
	pub fn	get_random_value(&mut self, range: usize) -> usize
	{
		let mut rng = rand::thread_rng();
		let number: usize = rng.gen_range(0..range as u32 + 1) as usize;

		return number;
	}

	pub fn	count_element(&mut self, element: usize) -> usize
	{
		let mut value: usize = 0;

		for i in 0..self.map.len()
		{
			for k in 0..self.map[i].len()
			{
				if (self.map[i][k] == element) {
					value += 1;
				}
			}
		}
		
		return value;
	}

	pub fn	add_apple(&mut self)
	{
		let mut coords: Vec<[usize; 2]> = Vec::new();

		for i in 0..self.map.len()
		{
			for k in 0..self.map[i].len()
			{
				if (self.map[i][k] == VOID) {
					coords.push([i, k]);
				}
			}
		}

		if (coords.len() == 0) {
			return;
		}

		let value: usize = self.get_random_value(coords.len() - 1);

		let x = coords[value][0];
		let y = coords[value][1];

		self.map[x][y] = APPLE;
	}

	pub fn	remove_tail(&mut self)
	{
		let mut x: usize = 0;
		let mut y: usize = 0;

		let mut value: usize = VOID;

		for i in 0..self.map.len()
		{
			for k in 0..self.map[i].len()
			{
				if (self.map[i][k] > value)
				{
					value = self.map[i][k];

					x = k;
					y = i;
				}
			}
		}

		self.map[y][x] = VOID;
	}

	pub fn	add_player(&mut self)
	{
		let x: usize = self.map_width / 2;
		let y = self.map_height / 2;

		self.map[y][x] = HEAD;
		self.map[y][x - 1] = HEAD + 1;
		self.map[y][x - 2] = HEAD + 2;

		self.x = x;
		self.y = y;
	}
}
