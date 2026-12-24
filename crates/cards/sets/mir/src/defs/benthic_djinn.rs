use crate::helpers::*;
use crate::ids::BENTHIC_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Benthic Djinn: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// At the beginning of your upkeep, you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENTHIC_DJINN,
        "Benthic Djinn",
        "{2}{U}{B}",
        &["Djinn"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Islandwalk])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            lose(2, PlayerRef::Controller),
        )
        .with_text("At the beginning of your upkeep, you lose 2 life."),
    )
}
