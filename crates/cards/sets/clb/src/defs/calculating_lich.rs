use crate::helpers::*;
use crate::ids::CALCULATING_LICH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Calculating Lich: Menace
// Whenever a creature attacks one of your opponents, that player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALCULATING_LICH,
        "Calculating Lich",
        "{4}{B}{B}",
        &["Zombie", "Wizard"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Menace])
    // Rules 508.1b / 508.3a: once for each creature declared attacking the
    // player (not their planeswalker), whoever controls it.
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().attacking_player(ControllerFilter::Opponent)),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever a creature attacks one of your opponents, that player loses 1 life."),
    )
}
