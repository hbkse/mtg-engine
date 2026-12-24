use crate::ids::SLUMBERING_TRUDGE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Slumbering Trudge: This creature enters with a number of stun counters on it equal to three minus X. If X is 2 or less, it enters tapped. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLUMBERING_TRUDGE,
        "Slumbering Trudge",
        "{X}{G}",
        &["Plant", "Beast"],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::Named("stun".to_string()),
        count: Amount::Minus(Box::new(Amount::Fixed(3)), Box::new(Amount::X)),
        condition: None,
    }))
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: Amount::X,
            n: 3,
        })),
        StaticAbility::EntersTapped {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
