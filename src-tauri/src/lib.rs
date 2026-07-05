#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub mod audio;
pub mod commands;
pub mod config;
pub mod error;
pub mod hotkey;
pub mod llm;
pub mod state;
pub mod tray;
pub mod types;
