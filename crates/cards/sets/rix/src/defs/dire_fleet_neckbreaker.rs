use crate::ids::DIRE_FLEET_NECKBREAKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dire Fleet Neckbreaker: Attacking Pirates you control get +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIRE_FLEET_NECKBREAKER,
        "Dire Fleet Neckbreaker",
        "{2}{B}{R}",
        &["Orc", "Pirate"],
        3,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Pirate")
            .you_control()
            .attacking(),
        2,
        0,
    ))
}
