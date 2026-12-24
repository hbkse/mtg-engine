use crate::helpers::*;
use crate::ids::GRAB_THE_PRIZE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Grab the Prize: As an additional cost to cast this spell, discard a card.
// Draw two cards. If the discarded card wasn't a land card, Grab the Prize deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRAB_THE_PRIZE, "Grab the Prize", "{1}{R}")
        // Rule 601.2b: an additional cost.
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::when(
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::PaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                    })),
                    each_opponent_damage(2),
                ),
            ]),
        )
}
