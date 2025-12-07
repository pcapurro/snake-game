// Importation de tout le code de core/
use crate::core::*;

impl Snake
{
    pub fn  turn_left(&mut self)
    {
        if (self.direction == RIGHT) {
            return;
        }

        // println!("Left");
        self.direction = LEFT;
    }

    pub fn  turn_right(&mut self)
    {
        if (self.direction == LEFT) {
            return;
        }

        // println!("Right");
        self.direction = RIGHT;
    }

    pub fn  turn_up(&mut self)
    {
        if (self.direction == DOWN) {
            return;
        }

        // println!("Up");
        self.direction = UP;
    }

    pub fn  turn_down(&mut self)
    {
        if (self.direction == UP) {
            return;
        }

        // println!("Down");
        self.direction = DOWN;
    }

	pub fn	move_player(&mut self) -> usize
	{
		let mut new_x: isize = self.x as isize;
		let mut new_y: isize = self.y as isize;

        match (self.direction)
        {
            UP => new_y -= 1,
            DOWN => new_y += 1,
            LEFT => new_x -= 1,
            RIGHT => new_x += 1,
            _ => (),
        }

        if (new_x < 0 || new_x as usize >= self.map_width
            || new_y < 0 || new_y as usize >= self.map_height) {
            return FAIL;
        }

        if (self.map[new_y as usize][new_x as usize] != VOID
            && self.map[new_y as usize][new_x as usize] != APPLE) {
            return FAIL;
        }
        else
        {
            if (self.map[new_y as usize][new_x as usize] != APPLE) {
                self.remove_tail();
            }
            else
            {
                self.apples += 1;
                self.length += RATIO;
            }
            
            if (self.distance < MAX_DIST) {
                self.distance += RATIO;
            }

            self.map[self.y][self.x] = HEAD + 1;

            self.x = new_x as usize;
            self.y = new_y as usize;

            self.map[self.y][self.x] = HEAD;

            for i in 0..self.map.len()
            {
                for k in 0..self.map[i].len()
                {
                    if (self.map[i][k] >= HEAD + 1) {
                        self.map[i][k] += 1;
                    }
                }
            }
        }

        return SUCCESS;
	}
}
