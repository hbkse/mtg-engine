use crate::ids::MAGMATIC_INSIGHT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Magmatic Insight: As an additional cost to cast this spell, discard a land card.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAGMATIC_INSIGHT, "Magmatic Insight", "{R}")
        // Rule 601.2b: an additional cost.
        .with_ability(Ability::AdditionalCost(Cost::DiscardMatching(
            ObjectFilter::card_in_hand().with_type(Land),
        )))
        .spell(vec![], Effect::draw(2))
}
