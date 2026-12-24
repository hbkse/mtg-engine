use crate::helpers::*;
use crate::ids::WILDFIRE_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;

// Wildfire Elemental: Whenever an opponent is dealt noncombat damage, creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDFIRE_ELEMENTAL,
        "Wildfire Elemental",
        "{2}{R}{R}",
        &["Elemental"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::player_dealt_damage(Who::Opponent, Some(false)),
            vec![],
            pump_team(1, 0),
        )
        .with_text("Whenever an opponent is dealt noncombat damage, creatures you control get +1/+0 until end of turn."),
    )
}
