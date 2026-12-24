use crate::ids::SILVER_MYR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType;

// Silver Myr: {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVER_MYR, "Silver Myr", "{2}", &["Myr"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
}
