use crate::ids::GOLD_MYR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType;

// Gold Myr: {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOLD_MYR, "Gold Myr", "{2}", &["Myr"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana(ManaType::White))
}
