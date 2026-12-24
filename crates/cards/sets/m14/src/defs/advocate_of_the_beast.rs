use crate::helpers::*;
use crate::ids::ADVOCATE_OF_THE_BEAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Advocate of the Beast: At the beginning of your end step, put a +1/+1 counter on target Beast creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADVOCATE_OF_THE_BEAST,
        "Advocate of the Beast",
        "{2}{G}",
        &["Elf", "Shaman"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Beast").you_control(),
            )],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text(
            "At the beginning of your end step, put a +1/+1 counter on target Beast creature you control.",
        ),
    )
}
