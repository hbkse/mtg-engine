use crate::ids::VOICE_OF_THE_BLESSED;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Voice of the Blessed: Whenever you gain life, put a +1/+1 counter on this creature.
// As long as this creature has four or more +1/+1 counters on it, it has flying and vigilance.
// As long as this creature has ten or more +1/+1 counters on it, it has indestructible.
pub fn card() -> CardDefinition {
    let counters = |n: i32| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
        },
        n,
    };
    let grant = |k: Keyword| StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self(),
        ability: Box::new(Ability::Keyword(k)),
    };
    CardDefinition::creature(
        VOICE_OF_THE_BLESSED,
        "Voice of the Blessed",
        "{W}{W}",
        &["Spirit", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on this creature."),
    )
    .with_ability(Ability::as_long_as(counters(4), grant(Keyword::Flying)))
    .with_ability(Ability::as_long_as(counters(4), grant(Keyword::Vigilance)))
    .with_ability(Ability::as_long_as(
        counters(10),
        grant(Keyword::Indestructible),
    ))
}
