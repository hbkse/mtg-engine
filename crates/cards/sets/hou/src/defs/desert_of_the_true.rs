use crate::ids::DESERT_OF_THE_TRUE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Desert of the True: This land enters tapped.
// {T}: Add {W}.
// Cycling {1}{W} ({1}{W}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(DESERT_OF_THE_TRUE, "Desert of the True")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(Ability::cycling("{1}{W}"))
}
