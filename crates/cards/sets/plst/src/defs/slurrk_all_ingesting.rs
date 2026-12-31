use crate::helpers::*;
use crate::ids::SLURRK_ALL_INGESTING;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Slurrk, All-Ingesting: Slurrk enters with five +1/+1 counters on it.
// Whenever Slurrk or another creature you control dies, if it had a +1/+1 counter on it, put a +1/+1 counter on each creature you control that has a +1/+1 counter on it.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    let with_counter = || creatures_you_control().with_counter(CounterKind::PlusOnePlusOne);
    CardDefinition::creature(
        SLURRK_ALL_INGESTING,
        "Slurrk, All-Ingesting",
        "{5}{G}",
        &["Ooze"],
        0,
        0,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(5),
        condition: None,
    }))
    .with_ability(
        // Rule 603.10a: judged as the creature last existed on the
        // battlefield, counters included.
        Ability::triggered(
            Trigger::dies(
                this_or(creatures_you_control()).with_counter(CounterKind::PlusOnePlusOne),
            ),
            vec![],
            plus_one_counter(Objects::Matching(with_counter())),
        )
        .with_text("Whenever Slurrk or another creature you control dies, if it had a +1/+1 counter on it, put a +1/+1 counter on each creature you control that has a +1/+1 counter on it."),
    )
}
