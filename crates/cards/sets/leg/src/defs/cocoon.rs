use crate::helpers::*;
use crate::ids::COCOON;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cocoon: Enchant creature you control
// When this Aura enters, tap enchanted creature and put three pupa counters on this Aura.
// Enchanted creature doesn't untap during your untap step if this Aura has a pupa counter on it.
// At the beginning of your upkeep, remove a pupa counter from this Aura. If you can't, sacrifice it, put a +1/+1 counter on enchanted creature, and that creature gains flying.
pub fn card() -> CardDefinition {
    let pupa = || named("pupa");
    CardDefinition::aura(
        COCOON,
        "Cocoon",
        "{G}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::Tap(Objects::Attached),
                put_counters(Objects::This, pupa(), 3),
            ]),
        )
        .with_text("When this Aura enters, tap enchanted creature and put three pupa counters on this Aura."),
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().with_counter(pupa()),
        },
        StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().with_counter(pupa()),
                },
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: pupa(),
                    count: Amount::Fixed(1),
                },
                Effect::seq(vec![
                    Effect::call("creature", Objects::Attached),
                    Effect::sacrifice(Objects::This),
                    plus_one_counter(Objects::named("creature")),
                    gains_keyword_indefinitely(Objects::named("creature"), Keyword::Flying),
                ]),
            ),
        )
        .with_text("At the beginning of your upkeep, remove a pupa counter from this Aura. If you can't, sacrifice it, put a +1/+1 counter on enchanted creature, and that creature gains flying."),
    )
}
