use crate::ids::IRON_MYR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType;

// Iron Myr: {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRON_MYR, "Iron Myr", "{2}", &["Myr"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana(ManaType::Red))
}
