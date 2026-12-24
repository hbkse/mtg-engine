use crate::ids::STRONGHOLD_TASKMASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Stronghold Taskmaster: Other black creatures get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRONGHOLD_TASKMASTER,
        "Stronghold Taskmaster",
        "{2}{B}{B}",
        &["Giant", "Minion"],
        4,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature().color(Color::Black).other(),
        -1,
        -1,
    ))
}
