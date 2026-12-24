use crate::helpers::*;
use crate::ids::SPINAL_CENTIPEDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Spinal Centipede: When this creature dies, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINAL_CENTIPEDE,
        "Spinal Centipede",
        "{2}{B}",
        &["Insect"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::dies(
                mtg_engine_core::target::ObjectFilter::attached_self(),
            ),
            vec![TargetSpec::creature().you_control()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("When this creature dies, put a +1/+1 counter on target creature you control."),
    )
}
