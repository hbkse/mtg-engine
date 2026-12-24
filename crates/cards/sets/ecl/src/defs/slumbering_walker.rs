use crate::helpers::*;
use crate::ids::SLUMBERING_WALKER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slumbering Walker: This creature enters with two -1/-1 counters on it.
// At the beginning of your end step, you may remove a counter from this creature. When you do, return target creature card with power 2 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLUMBERING_WALKER,
        "Slumbering Walker",
        "{3}{W}{W}",
        &["Giant", "Warrior"],
        4,
        7,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                // "You may remove a counter": up to one, chosen as it resolves.
                Effect::remove_up_to_counters(Objects::This, 1).named("counters"),
                // Rule 603.12: a reflexive trigger, only if one was removed.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("counters"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            creature_card_in_your_graveyard().max_power(2),
                        )],
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }),
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your end step, you may remove a counter from this creature. When you do, return target creature card with power 2 or less from your graveyard to the battlefield."),
    )
}
