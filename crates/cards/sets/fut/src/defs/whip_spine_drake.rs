use crate::ids::WHIP_SPINE_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Whip-Spine Drake: Flying
// Morph {2}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHIP_SPINE_DRAKE,
        "Whip-Spine Drake",
        "{3}{U}{U}",
        &["Drake"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::morph("{2}{W}"))
}
