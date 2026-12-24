use crate::ids::STARFIGHTER_PILOT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Starfighter Pilot: Whenever this creature becomes tapped, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARFIGHTER_PILOT,
        "Starfighter Pilot",
        "{1}{W}",
        &["Human", "Pilot"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::surveil(1),
        )
        .with_text("Whenever this creature becomes tapped, surveil 1."),
    )
}
