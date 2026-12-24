use crate::ids::LEADEN_MYR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType;

// Leaden Myr: {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEADEN_MYR, "Leaden Myr", "{2}", &["Myr"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana(ManaType::Black))
}
