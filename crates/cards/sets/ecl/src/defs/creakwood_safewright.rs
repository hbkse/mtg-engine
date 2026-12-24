use crate::helpers::*;
use crate::ids::CREAKWOOD_SAFEWRIGHT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Creakwood Safewright: This creature enters with three -1/-1 counters on it.
// At the beginning of your end step, if there is an Elf card in your graveyard and this creature has a -1/-1 counter on it, remove a -1/-1 counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CREAKWOOD_SAFEWRIGHT,
        "Creakwood Safewright",
        "{1}{B}",
        &["Elf", "Warrior"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::All(vec![
                Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_graveyard().you_own().subtype("Elf")),
                    n: 1,
                },
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self()
                        .with_counter(CounterKind::MinusOneMinusOne),
                },
            ]),
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your end step, if there is an Elf card in your graveyard and this creature has a -1/-1 counter on it, remove a -1/-1 counter from this creature."),
    )
}
