use crate::helpers::*;
use crate::ids::TEYOS_LIGHTSHIELD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Teyo's Lightshield: When this creature enters, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEYOS_LIGHTSHIELD,
        "Teyo's Lightshield",
        "{2}{W}",
        &["Illusion"],
        0,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, put a +1/+1 counter on target creature you control.",
        ),
    )
}
