use crate::helpers::*;
use crate::ids::STORM_FLEET_SPY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Storm Fleet Spy: Raid — When this creature enters, if you attacked this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_FLEET_SPY,
        "Storm Fleet Spy",
        "{2}{U}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_ability(
        raid_etb(Effect::draw(1))
            .with_text("Raid — When this creature enters, if you attacked this turn, draw a card."),
    )
}
