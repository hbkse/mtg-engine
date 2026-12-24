use crate::ids::MYR_SUPERION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Myr Superion: Spend only mana produced by creatures to cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_SUPERION, "Myr Superion", "{2}", &["Myr"], 5, 6)
        .also_type(CardType::Artifact)
        .with_ability(Ability::spend_only_mana_from(ObjectFilter::creature()))
}
