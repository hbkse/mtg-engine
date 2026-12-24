use crate::ids::BARKHIDE_MAULER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Barkhide Mauler: Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARKHIDE_MAULER,
        "Barkhide Mauler",
        "{4}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(Ability::cycling("{2}"))
}
