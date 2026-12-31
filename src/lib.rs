// Library crate exposing the game modules for integration tests.
// src/main.rs keeps its own `mod` declarations, so the binary is
// unaffected; tests use `ten_top::...` paths.
pub mod common;
pub mod countertop;
pub mod cooler;
pub mod cutting_board;
pub mod day;
pub mod food;
pub mod game_state;
pub mod griddle;
pub mod ingredient;
pub mod mess;
pub mod moveable;
pub mod patron;
pub mod plate;
pub mod purchase;
pub mod recipe;
pub mod register;
pub mod rent;
pub mod scene;
pub mod splash_page;
pub mod table;
pub mod trash_can;
pub mod wages;
pub mod worker;
pub mod workstation;
