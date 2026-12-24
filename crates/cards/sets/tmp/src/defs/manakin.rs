use crate::ids::MANAKIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType;

// Manakin: {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MANAKIN, "Manakin", "{2}", &["Construct"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
