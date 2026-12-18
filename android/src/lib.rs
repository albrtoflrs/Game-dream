//! Punto de entrada en Android (NativeActivity): `#[bevy_main]` genera
//! `android_main`, que guarda la actividad y llama a `main`.

use bevy::prelude::*;

#[bevy_main]
fn main() {
    game_dream::run();
}
