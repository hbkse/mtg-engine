use crate::ids::SEASIDE_CITADEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Green, White};

// Seaside Citadel: This land enters tapped.
// {T}: Add {G}, {W}, or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SEASIDE_CITADEL, "Seaside Citadel")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, White, Blue]))
}
