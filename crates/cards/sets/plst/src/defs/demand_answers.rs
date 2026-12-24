use crate::ids::DEMAND_ANSWERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Demand Answers: As an additional cost to cast this spell, sacrifice an artifact or discard a card.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEMAND_ANSWERS, "Demand Answers", "{1}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeOrDiscard {
            sacrifice: ObjectFilter::permanent().with_type(Artifact).you_control(),
            discard: ObjectFilter::card_in_hand(),
        }))
        .spell(vec![], Effect::draw(2))
}
