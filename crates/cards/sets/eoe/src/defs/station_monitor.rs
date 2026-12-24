use crate::helpers::*;
use crate::ids::STATION_MONITOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Station Monitor: Whenever you cast your second spell each turn, create a 1/1 colorless Drone artifact creature token with flying and "This token can block only creatures with flying."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STATION_MONITOR,
        "Station Monitor",
        "{W}{U}",
        &["Lizard", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::create_tokens(token("eoe", token_ids::DRONE_1_1_COLORLESS), 1),
        )
        .with_text("Whenever you cast your second spell each turn, create a 1/1 colorless Drone artifact creature token with flying and \"This token can block only creatures with flying.\""),
    )
}
