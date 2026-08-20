//! Authored companion portrait pairs embedded into desktop and WebGL builds.

use macroquad::prelude::{FilterMode, Texture2D};

use super::art_helpers::embedded_texture;

macro_rules! portrait_pair {
    ($key:literal) => {
        (
            $key,
            embedded_texture(
                include_bytes!(concat!("../../assets/images/portraits/", $key, ".png")),
                FilterMode::Linear,
            ),
            embedded_texture(
                include_bytes!(concat!("../../assets/images/portraits/", $key, "_boy.png")),
                FilterMode::Linear,
            ),
        )
    };
}

macro_rules! portrait_catalog {
    ($($key:literal),+ $(,)?) => {
        #[cfg(test)]
        pub(super) const PORTRAIT_KEYS: &[&str] = &[$($key),+];

        pub(super) fn load_portraits() -> Vec<(&'static str, Texture2D, Texture2D)> {
            vec![$(portrait_pair!($key)),+]
        }
    };
}

portrait_catalog!(
    "slime_companion_portrait",
    "residue_slime_portrait",
    "imp_runner_portrait",
    "golemkin_warden_portrait",
    "harpy_lookout_portrait",
    "lamia_routekeeper_portrait",
    "minotaur_porter_portrait",
    "moth_archivist_portrait",
    "wyrm_registrar_portrait",
    "gargoyle_stairwarden_portrait",
    "revenant_chorister_portrait",
    "salamander_corekeeper_portrait",
    "mirror_drake_cartographer_portrait",
    "mycelial_apothecary_portrait",
    "abyssal_bellkeeper_portrait",
    "threadseer_weaver_portrait",
    "void_lantern_portrait",
    "rootbound_colossus_portrait",
);

#[cfg(test)]
mod tests;
