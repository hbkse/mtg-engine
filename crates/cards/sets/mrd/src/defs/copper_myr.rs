use crate::ids::COPPER_MYR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType;

// Copper Myr: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COPPER_MYR, "Copper Myr", "{2}", &["Myr"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana(ManaType::Green))
}
