use crate::ids::LURCHING_ROTBEAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Lurching Rotbeast: Cycling {B} ({B}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LURCHING_ROTBEAST,
        "Lurching Rotbeast",
        "{3}{B}",
        &["Zombie", "Beast"],
        4,
        2,
    )
    .with_ability(Ability::cycling("{B}"))
}
