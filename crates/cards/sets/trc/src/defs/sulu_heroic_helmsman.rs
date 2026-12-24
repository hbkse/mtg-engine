use crate::ids::SULU_HEROIC_HELMSMAN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sulu, Heroic Helmsman: Sulu stations Spacecraft and crews Vehicles as though his power were tripled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SULU_HEROIC_HELMSMAN,
        "Sulu, Heroic Helmsman",
        "{1}{W}",
        &["Human", "Pilot"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(
        StaticAbility::stations_and_crews_as_though_power_multiplied(
            ObjectFilter::attached_self(),
            3,
        ),
    ))
}
