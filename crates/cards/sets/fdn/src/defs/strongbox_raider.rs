use crate::helpers::*;
use crate::ids::STRONGBOX_RAIDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayUntil};

// Strongbox Raider: Raid — When this creature enters, if you attacked this turn, exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRONGBOX_RAIDER,
        "Strongbox Raider",
        "{2}{R}{R}",
        &["Orc", "Pirate"],
        5,
        2,
    )
    .with_ability(Ability::triggered_if(
        Trigger::this_enters(),
        Condition::you_attacked_this_turn(),
        vec![],
        may_play_top(2, Some(1), PlayUntil::EndOfYourNextTurn),
    ).with_text("Raid — When this creature enters, if you attacked this turn, exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card."))
}
