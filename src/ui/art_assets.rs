//! Authored thumbnail and story-art assets with procedural fallbacks.

use std::cell::RefCell;

use macroquad::prelude::*;

const ROOM_KEYS: [&str; 4] = [
    "common_room",
    "packroom_annex",
    "nursery_wing",
    "reception_hall",
];
const BUILDING_KEYS: [&str; 13] = [
    "slime_pool",
    "nursery_habitat",
    "residue_alchemy_bench",
    "forge_corner",
    "recovery_baths",
    "recovery_lounge",
    "hatchery_scrying_pool",
    "species_archive",
    "tower_route_cartography",
    "guild_room_renovation",
    "relic_residue_condenser",
    "prestige_hospitality_wing",
    "reliquary_vault",
];
const FLOOR_KEYS: [&str; 25] = [
    "floor_1_slick_cellars",
    "drowned_larder",
    "lamp_gallery",
    "cistern_stair",
    "foremans_rest",
    "floor_2_molten_baths",
    "flue_warrens",
    "slagworks",
    "boiler_cathedral",
    "cinder_nursery",
    "floor_3_gilded_kennels",
    "menagerie_walk",
    "handlers_vault",
    "broodpens",
    "auction_floor",
    "sealed_archive",
    "cartogram_vault",
    "the_reliquary",
    "instrument_halls",
    "the_understair",
    "the_long_descent",
    "chorus_vault",
    "hollow_works",
    "threshold_ward",
    "tower_core",
];
const DEEP_FLOOR_KEYS: [&str; 10] = [
    "mirror_foundry",
    "pale_orchard",
    "resonance_bridge",
    "loom_vault",
    "inverted_belfry",
    "rootward_infirmary",
    "glass_tide",
    "buried_chorus",
    "first_design",
    "worldroot_gate",
];
const ABYSS_FLOOR_KEYS: [&str; 4] = [
    "abyssal_observatory",
    "root_cathedral",
    "blackwater_archive",
    "crown_of_the_worldroot",
];
const PATRON_KEYS: [&str; 7] = [
    "curious_local",
    "caravan_captain",
    "tower_scholar",
    "cartographer_syndicate",
    "underworks_physician",
    "bellwarden_delegation",
    "ward_envoy",
];

pub(super) struct ArtAssets {
    room_atlas: Texture2D,
    building_atlas: Texture2D,
    floor_atlas: Texture2D,
    deep_floor_atlas: Texture2D,
    abyss_floor_atlas: Texture2D,
    patron_atlas: Texture2D,
    opening_story_cg: Texture2D,
    egg_art: Texture2D,
}

thread_local! {
    static ART_ASSETS: RefCell<Option<ArtAssets>> = const { RefCell::new(None) };
}

pub(super) fn with_art_assets<R>(draw: impl FnOnce(&ArtAssets) -> R) -> R {
    ART_ASSETS.with(|cell| {
        if cell.borrow().is_none() {
            *cell.borrow_mut() = Some(ArtAssets::load());
        }
        let assets = cell.borrow();
        draw(assets.as_ref().expect("authored art should be initialized"))
    })
}

impl ArtAssets {
    fn load() -> Self {
        Self {
            room_atlas: embedded_texture(include_bytes!(
                "../../assets/images/atlases/room_thumbnails_atlas.png"
            )),
            building_atlas: embedded_texture(include_bytes!(
                "../../assets/images/atlases/building_thumbnails_atlas.png"
            )),
            floor_atlas: embedded_texture(include_bytes!(
                "../../assets/images/atlases/floor_thumbnails_atlas.png"
            )),
            deep_floor_atlas: embedded_texture(include_bytes!(
                "../../assets/images/atlases/deep_floor_thumbnails_atlas.png"
            )),
            abyss_floor_atlas: embedded_texture(include_bytes!(
                "../../assets/images/atlases/abyss_floor_atlas.png"
            )),
            patron_atlas: embedded_texture(include_bytes!(
                "../../assets/images/atlases/patron_portraits_atlas.png"
            )),
            opening_story_cg: embedded_texture(include_bytes!(
                "../../assets/images/scenes/opening_story_cg.png"
            )),
            egg_art: embedded_texture(include_bytes!(
                "../../assets/images/atlases/egg_inventory.png"
            )),
        }
    }
}

fn embedded_texture(bytes: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(bytes, None);
    texture.set_filter(FilterMode::Linear);
    texture
}

fn slot_for_key(keys: &[&str], key: &str) -> Option<usize> {
    keys.iter().position(|candidate| *candidate == key)
}

fn draw_tile(
    texture: &Texture2D,
    columns: usize,
    rows: usize,
    slot: Option<usize>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> bool {
    let Some(slot) = slot.filter(|slot| *slot < columns * rows) else {
        return false;
    };
    let cell_w = texture.width() / columns as f32;
    let cell_h = texture.height() / rows as f32;
    let source = Rect::new(
        (slot % columns) as f32 * cell_w,
        (slot / columns) as f32 * cell_h,
        cell_w,
        cell_h,
    );
    draw_texture_ex(
        texture,
        x,
        y,
        WHITE,
        DrawTextureParams {
            source: Some(source),
            dest_size: Some(vec2(w, h)),
            ..Default::default()
        },
    );
    true
}

pub(super) fn draw_room_thumbnail_art(room_id: &str, x: f32, y: f32, w: f32, h: f32) -> bool {
    with_art_assets(|assets| {
        draw_tile(
            &assets.room_atlas,
            2,
            2,
            slot_for_key(&ROOM_KEYS, room_id),
            x,
            y,
            w,
            h,
        )
    })
}

pub(super) fn draw_building_thumbnail_art(
    building_id: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> bool {
    with_art_assets(|assets| {
        draw_tile(
            &assets.building_atlas,
            4,
            4,
            slot_for_key(&BUILDING_KEYS, building_id),
            x,
            y,
            w,
            h,
        )
    })
}

pub(super) fn draw_floor_thumbnail_art(floor_id: &str, x: f32, y: f32, w: f32, h: f32) -> bool {
    with_art_assets(|assets| {
        draw_tile(
            &assets.floor_atlas,
            5,
            5,
            slot_for_key(&FLOOR_KEYS, floor_id),
            x,
            y,
            w,
            h,
        ) || draw_tile(
            &assets.deep_floor_atlas,
            5,
            2,
            slot_for_key(&DEEP_FLOOR_KEYS, floor_id),
            x,
            y,
            w,
            h,
        ) || draw_tile(
            &assets.abyss_floor_atlas,
            2,
            2,
            slot_for_key(&ABYSS_FLOOR_KEYS, floor_id),
            x,
            y,
            w,
            h,
        )
    })
}

pub(super) fn draw_patron_art(archetype_id: &str, x: f32, y: f32, w: f32, h: f32) -> bool {
    with_art_assets(|assets| {
        draw_tile(
            &assets.patron_atlas,
            4,
            2,
            slot_for_key(&PATRON_KEYS, archetype_id),
            x,
            y,
            w,
            h,
        )
    })
}

pub(super) fn draw_opening_story_cg(x: f32, y: f32, w: f32, h: f32) -> bool {
    with_art_assets(|assets| {
        draw_texture_ex(
            &assets.opening_story_cg,
            x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                ..Default::default()
            },
        );
        true
    })
}

pub(super) fn draw_egg_art(x: f32, y: f32, w: f32, h: f32) -> bool {
    with_art_assets(|assets| {
        draw_texture_ex(
            &assets.egg_art,
            x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                ..Default::default()
            },
        );
        true
    })
}

#[cfg(test)]
mod tests;
