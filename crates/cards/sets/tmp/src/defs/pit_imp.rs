use crate::helpers::*;
use crate::ids::PIT_IMP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Pit Imp: Flying
// {B}: This creature gets +1/+0 until end of turn. Activate no more than twice each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PIT_IMP, "Pit Imp", "{B}", &["Imp"], 0, 1)
        .with_keywords(&[Keyword::Flying])
        // Rule 602.5b: this ability's own activations this turn.
        .with_ability(
            activated(
                vec![mana("{B}")],
                vec![],
                Effect::pump_self(1, 0),
                false,
                false,
                Some(Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::CountEvents {
                        event: EventFilter::new(EventKind::AbilityActivated)
                            .with(EventPredicate::ThisAbility),
                        window: Window::ThisTurn,
                    },
                    n: 2,
                }))),
            )
            .with_text("{B}: This creature gets +1/+0 until end of turn. Activate no more than twice each turn."),
        )
}
