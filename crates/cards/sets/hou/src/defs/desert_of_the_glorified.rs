use crate::ids::DESERT_OF_THE_GLORIFIED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Desert of the Glorified: This land enters tapped.
// {T}: Add {B}.
// Cycling {1}{B} ({1}{B}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(DESERT_OF_THE_GLORIFIED, "Desert of the Glorified")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(Ability::cycling("{1}{B}"))
}
