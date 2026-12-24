use crate::helpers::*;
use crate::ids::PULSE_TRACKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Pulse Tracker: Whenever this creature attacks, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PULSE_TRACKER,
        "Pulse Tracker",
        "{B}",
        &["Vampire", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::when_attacks(lose(1, PlayerRef::EachOpponent))
            .with_text("Whenever this creature attacks, each opponent loses 1 life."),
    )
}
