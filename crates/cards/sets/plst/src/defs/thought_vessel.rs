use crate::ids::THOUGHT_VESSEL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Thought Vessel: You have no maximum hand size.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THOUGHT_VESSEL, "Thought Vessel", "{2}")
        .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
