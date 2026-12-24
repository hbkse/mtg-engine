use crate::helpers::*;
use crate::ids::DWARVEN_LIGHTSMITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Dwarven Lightsmith: Assist (Another player can pay up to {5} of this spell's cost.)
// When this creature enters, creatures your team controls get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_LIGHTSMITH,
        "Dwarven Lightsmith",
        "{5}{W}",
        &["Dwarf", "Cleric"],
        3,
        4,
    )
    .with_ability(Ability::assist())
    .with_ability(Ability::when_enters(pump_team(1, 1)).with_text(
        "When this creature enters, creatures your team controls get +1/+1 until end of turn.",
    ))
}
