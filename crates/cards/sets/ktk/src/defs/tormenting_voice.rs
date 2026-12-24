use crate::ids::TORMENTING_VOICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tormenting Voice: As an additional cost to cast this spell, discard a card. Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TORMENTING_VOICE, "Tormenting Voice", "{1}{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(vec![], Effect::draw(2))
}
