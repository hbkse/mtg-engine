use crate::helpers::*;
use crate::ids::BRISTLEBANE_BATTLER;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Bristlebane Battler: Trample, ward {2}
// This creature enters with five -1/-1 counters on it.
// Whenever another creature you control enters while this creature has a -1/-1 counter on it, remove a -1/-1 counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRISTLEBANE_BATTLER,
        "Bristlebane Battler",
        "{1}{G}",
        &["Kithkin", "Soldier"],
        6,
        6,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(5),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            // Rule 603.2: "while" is checked only as the creature enters.
            Trigger::While {
                trigger: Box::new(Trigger::enters(creatures_you_control().other())),
                condition: Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self()
                        .with_counter(CounterKind::MinusOneMinusOne),
                },
            },
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever another creature you control enters while this creature has a -1/-1 counter on it, remove a -1/-1 counter from this creature."),
    )
}
