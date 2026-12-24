use crate::ids::TRESSERHORN_SINKS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType;

// Tresserhorn Sinks: This land enters tapped.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(TRESSERHORN_SINKS, "Tresserhorn Sinks")
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Black,
            ManaType::Red,
        ]))
}
