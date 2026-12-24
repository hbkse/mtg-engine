use crate::ids::SANCTUM_CUSTODIAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Sanctum Custodian: {T}: Prevent the next 2 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANCTUM_CUSTODIAN,
        "Sanctum Custodian",
        "{2}{W}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
        )
        .with_text("{T}: Prevent the next 2 damage that would be dealt to any target this turn."),
    )
}
