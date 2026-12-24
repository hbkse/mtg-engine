use crate::ids::DIVIDE_BY_ZERO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Divide by Zero: Return target spell or permanent with mana value 1 or greater to its owner's hand.
// Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIVIDE_BY_ZERO, "Divide by Zero", "{2}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any)
                .any_of(vec![ObjectFilter::spell(), ObjectFilter::permanent()])
                .min_mana_value(1),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::learn(),
        ]),
    )
}
