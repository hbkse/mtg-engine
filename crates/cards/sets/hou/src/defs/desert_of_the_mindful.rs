use crate::ids::DESERT_OF_THE_MINDFUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Desert of the Mindful: This land enters tapped.
// {T}: Add {U}.
// Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(DESERT_OF_THE_MINDFUL, "Desert of the Mindful")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(Ability::cycling("{1}{U}"))
}
