use crate::helpers::*;
use crate::ids::NINE_LIVES_FAMILIAR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Nine-Lives Familiar: This creature enters with eight revival counters on it if you cast it. When this creature dies, if it had a revival counter on it, return it to the battlefield with one fewer revival counter on it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NINE_LIVES_FAMILIAR,
        "Nine-Lives Familiar",
        "{1}{B}{B}",
        &["Cat"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("revival"),
        count: Amount::Fixed(8),
        condition: Some(Condition::YouCastIt),
    }))
    .with_ability(Ability::triggered_if(
        Trigger::dies(ObjectFilter::attached_self()),
        Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::Triggering,
                what: Quantity::Counters(named("revival")),
            },
            n: 1,
        },
        vec![],
        at_next_end_step(Effect::PutOntoBattlefield {
            what: Objects::Triggering,
            // Rule 110.2a: whoever controls the ability.
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![(
                named("revival"),
                Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Counters(named("revival")),
                    }),
                    -1,
                ),
            )],
        }),
    ).with_text("When this creature dies, if it had a revival counter on it, return it to the battlefield with one fewer revival counter on it at the beginning of the next end step."))
}
