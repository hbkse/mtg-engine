use crate::helpers::*;
use crate::ids::BATTLEFIELD_MEDIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Battlefield Medic: {T}: Prevent the next X damage that would be dealt to target creature this turn, where X is the number of Clerics on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEFIELD_MEDIC,
        "Battlefield Medic",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::prevent_next_damage_to_target(0, number_of("Cleric")),
        )
        .with_text("{T}: Prevent the next X damage that would be dealt to target creature this turn, where X is the number of Clerics on the battlefield."),
    )
}
