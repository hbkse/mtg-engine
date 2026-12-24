use crate::helpers::*;
use crate::ids::GRUDGE_KEEPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Grudge Keeper: Whenever players finish voting, each opponent who voted for a choice you didn't vote for loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRUDGE_KEEPER,
        "Grudge Keeper",
        "{1}{B}",
        &["Zombie", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::players_finish_voting(),
            vec![],
            lose(2, PlayerRef::OpponentsVoting { for_yours: false }),
        )
        .with_text("Whenever players finish voting, each opponent who voted for a choice you didn't vote for loses 2 life."),
    )
}
