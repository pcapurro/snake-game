// Désactiver le warning de compilation (à retirer)
#![allow(unused)]

// Ratio
pub const RATIO: usize = 42;

// Directions du joueur
pub const UP: usize = 1;
pub const DOWN: usize = 2;
pub const LEFT: usize = 3;
pub const RIGHT: usize = 4;

// Etats d'une case
pub const VOID: usize = 0;
pub const APPLE: usize = 1;
pub const HEAD: usize = 2;

// Résultat d'un déplacement
pub const SUCCESS: usize = 42;
pub const FAIL: usize = 0;

// Distance maximale à afficher
pub const MAX_DIST: usize = 1000000;
