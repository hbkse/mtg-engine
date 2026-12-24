use crate::ids::GORE_HOUSE_CHAINWALKER;
use mtg_engine_core::card::CardDefinition;

// Gore-House Chainwalker: Unleash
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORE_HOUSE_CHAINWALKER,
        "Gore-House Chainwalker",
        "{1}{R}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .unleash()
}
