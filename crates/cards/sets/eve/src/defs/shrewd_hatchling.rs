use crate::helpers::*;
use crate::ids::SHREWD_HATCHLING;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shrewd Hatchling: This creature enters with four -1/-1 counters on it.
// {U/R}: Target creature can't block this creature this turn.
// Whenever you cast a blue spell, remove a -1/-1 counter from this creature.
// Whenever you cast a red spell, remove a -1/-1 counter from this creature.
pub fn card() -> CardDefinition {
    let remove_counter = |color: Color| {
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(color)),
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
    };
    CardDefinition::creature(
        SHREWD_HATCHLING,
        "Shrewd Hatchling",
        "{3}{U/R}",
        &["Elemental"],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{U/R}")],
            vec![TargetSpec::creature()],
            // The filter is judged with this creature as "this".
            Effect::restrict(
                Objects::Target(0),
                Restriction::CantBlockCreatures(ObjectFilter::attached_self()),
            ),
        )
        .with_text("{U/R}: Target creature can't block this creature this turn."),
    )
    .with_ability(
        remove_counter(Color::Blue).with_text(
            "Whenever you cast a blue spell, remove a -1/-1 counter from this creature.",
        ),
    )
    .with_ability(
        remove_counter(Color::Red)
            .with_text("Whenever you cast a red spell, remove a -1/-1 counter from this creature."),
    )
}
