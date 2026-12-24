use crate::helpers::*;
use crate::ids::DARING_MECHANIC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Daring Mechanic: {3}{W}: Put a +1/+1 counter on target Mount or Vehicle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARING_MECHANIC,
        "Daring Mechanic",
        "{2}{W}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![TargetSpec::object(mount_or_vehicle())],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("{3}{W}: Put a +1/+1 counter on target Mount or Vehicle."),
    )
}
