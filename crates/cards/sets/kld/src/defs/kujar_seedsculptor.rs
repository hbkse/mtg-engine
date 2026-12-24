use crate::helpers::*;
use crate::ids::KUJAR_SEEDSCULPTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Kujar Seedsculptor: When this creature enters, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KUJAR_SEEDSCULPTOR,
        "Kujar Seedsculptor",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, put a +1/+1 counter on target creature you control.",
        ),
    )
}
