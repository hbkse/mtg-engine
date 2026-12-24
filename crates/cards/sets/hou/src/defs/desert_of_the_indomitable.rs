use crate::ids::DESERT_OF_THE_INDOMITABLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Desert of the Indomitable: This land enters tapped.
// {T}: Add {G}.
// Cycling {1}{G} ({1}{G}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(DESERT_OF_THE_INDOMITABLE, "Desert of the Indomitable")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(Ability::cycling("{1}{G}"))
}
