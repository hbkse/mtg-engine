use crate::ids::VINESHAPER_MYSTIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Vineshaper Mystic: When this creature enters, put a +1/+1 counter on each of up to two target Merfolk you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINESHAPER_MYSTIC,
        "Vineshaper Mystic",
        "{2}{G}",
        &["Merfolk", "Shaman"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(ObjectFilter::permanent().subtype("Merfolk").you_control())
                    .up_to(Amount::Fixed(2)),
            ],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature enters, put a +1/+1 counter on each of up to two target Merfolk you control."),
    )
}
