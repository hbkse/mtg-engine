use crate::ids::SLICK_SEQUENCE;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slick Sequence: Slick Sequence deals 2 damage to any target. If you've cast another spell this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SLICK_SEQUENCE, "Slick Sequence", "{U}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(2, 0),
            // "Another" spell: one cast this turn other than this one (a
            // copy wasn't cast, 707.10, so for it the original counts).
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::CountEvents {
                        event: EventFilter::cast(Who::You, ObjectFilter::spell().other()),
                        window: Window::ThisTurn,
                    },
                    n: 1,
                },
                Effect::draw(1),
            ),
        ]),
    )
}
