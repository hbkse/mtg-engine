use crate::helpers::*;
use crate::ids::SEWER_RATS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Sewer Rats: {B}, Pay 1 life: This creature gets +1/+0 until end of turn. Activate no more than three times each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEWER_RATS, "Sewer Rats", "{B}", &["Rat"], 1, 1).with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::CountEvents {
                    event: EventFilter::new(EventKind::AbilityActivated)
                        .with(EventPredicate::ThisAbility),
                    window: Window::ThisTurn,
                },
                n: 3,
            }))),
            ..ActivatedAbility::new(
                vec![mana("{B}"), Cost::PayLife(1)],
                vec![],
                Effect::pump_self(1, 0),
            )
        })
        .with_text("{B}, Pay 1 life: This creature gets +1/+0 until end of turn. Activate no more than three times each turn."),
    )
}
