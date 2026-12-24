use crate::helpers::*;
use crate::ids::SLUDGE_CRAWLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sludge Crawler: Devoid (This card has no color.)
// Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card of their library.)
// {2}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLUDGE_CRAWLER,
        "Sludge Crawler",
        "{B}",
        &["Eldrazi", "Drone"],
        1,
        1,
    )
    .devoid()
    .with_ability(Ability::ingest())
    .with_ability(
        Ability::activated(vec![mana("{2}")], vec![], Effect::pump_self(1, 1))
            .with_text("{2}: This creature gets +1/+1 until end of turn."),
    )
}
