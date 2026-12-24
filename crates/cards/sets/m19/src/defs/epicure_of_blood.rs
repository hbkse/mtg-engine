use crate::helpers::*;
use crate::ids::EPICURE_OF_BLOOD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Epicure of Blood: Whenever you gain life, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EPICURE_OF_BLOOD,
        "Epicure of Blood",
        "{4}{B}",
        &["Vampire"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever you gain life, each opponent loses 1 life."),
    )
}
