use crate::ids::WALL_OF_SHIELDS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Wall of Shields: Defender (This creature can't attack.)
// Banding (If any creatures with banding you control are blocking a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_SHIELDS, "Wall of Shields", "{3}", &["Wall"], 0, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender, Keyword::Banding])
}
