use crate::ids::NOMAD_OUTPOST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Red, White};

// Nomad Outpost: This land enters tapped.
// {T}: Add {R}, {W}, or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(NOMAD_OUTPOST, "Nomad Outpost")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, White, Black]))
}
