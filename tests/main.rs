//! Every test of the game, in one program: a file of `tests/` is a module of it, so
//! a new file adds its line here. One program is linked once, and its tests share all
//! the threads, where a program a file would run one after another.

mod dependencies;
mod fight;
mod fighter;
mod house;
mod menu;
mod places;
mod player;
mod plays;
mod rules;
mod teach;
mod walker;
mod walks;
mod world;
