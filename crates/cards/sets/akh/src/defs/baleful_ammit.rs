use crate::helpers::*;
use crate::ids::BALEFUL_AMMIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Baleful Ammit: Lifelink
// When this creature enters, put a -1/-1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALEFUL_AMMIT,
        "Baleful Ammit",
        "{2}{B}",
        &["Crocodile", "Demon"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Lifelink])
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
