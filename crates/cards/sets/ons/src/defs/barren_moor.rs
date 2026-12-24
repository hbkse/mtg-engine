use crate::ids::BARREN_MOOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Barren Moor: This land enters tapped.
// {T}: Add {B}.
// Cycling {B} ({B}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(BARREN_MOOR, "Barren Moor")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(Ability::cycling("{B}"))
}
