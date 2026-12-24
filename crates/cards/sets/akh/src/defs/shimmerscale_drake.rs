use crate::ids::SHIMMERSCALE_DRAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Shimmerscale Drake: Flying
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIMMERSCALE_DRAKE,
        "Shimmerscale Drake",
        "{4}{U}",
        &["Drake"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::cycling("{2}"))
}
