use crate::ids::THRILL_OF_POSSIBILITY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thrill of Possibility: As an additional cost to cast this spell, discard a card. Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THRILL_OF_POSSIBILITY, "Thrill of Possibility", "{1}{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(vec![], Effect::draw(2))
}
