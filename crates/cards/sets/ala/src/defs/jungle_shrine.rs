use crate::ids::JUNGLE_SHRINE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Green, Red, White};

// Jungle Shrine: This land enters tapped.
// {T}: Add {R}, {G}, or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(JUNGLE_SHRINE, "Jungle Shrine")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, Green, White]))
}
