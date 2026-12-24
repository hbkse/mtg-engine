use crate::helpers::*;
use crate::ids::CROCODILE_OF_THE_CROSSING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Crocodile of the Crossing: Haste
// When this creature enters, put a -1/-1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROCODILE_OF_THE_CROSSING,
        "Crocodile of the Crossing",
        "{3}{G}",
        &["Crocodile"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text(
            "When this creature enters, put a -1/-1 counter on target creature you control.",
        ),
    )
}
