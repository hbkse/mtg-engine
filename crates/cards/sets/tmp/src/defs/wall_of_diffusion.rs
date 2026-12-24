use crate::helpers::*;
use crate::ids::WALL_OF_DIFFUSION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wall of Diffusion: Defender (This creature can't attack.)
// This creature can block creatures with shadow as though it had shadow.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_DIFFUSION,
        "Wall of Diffusion",
        "{1}{R}",
        &["Wall"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(blocks_as_though_it_had_shadow())
}
