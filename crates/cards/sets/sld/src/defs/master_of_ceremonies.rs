use crate::helpers::*;
use crate::ids::MASTER_OF_CEREMONIES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Master of Ceremonies: At the beginning of your upkeep, each opponent chooses money, friends, or secrets. For each player who chose money, you and that player each create a Treasure token. For each player who chose friends, you and that player each create a 1/1 green and white Citizen creature token. For each player who chose secrets, you and that player each draw a card.
pub fn card() -> CardDefinition {
    // Two players: "you and that player" are each player.
    let each_create =
        |id| Effect::create_tokens_for(PlayerRef::EachPlayer, token("ncc", id), Amount::Fixed(1));
    CardDefinition::creature(
        MASTER_OF_CEREMONIES,
        "Master of Ceremonies",
        "{3}{W}",
        &["Rhino", "Druid"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::ChosenBy {
                chooser: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChoiceOf(vec![
                    each_create(token_ids::TREASURE),
                    each_create(token_ids::CITIZEN_1_1_WHITE_GREEN),
                    Effect::DrawCards {
                        player: PlayerRef::EachPlayer,
                        count: Amount::Fixed(1),
                    },
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, each opponent chooses money, friends, or secrets. For each player who chose money, you and that player each create a Treasure token. For each player who chose friends, you and that player each create a 1/1 green and white Citizen creature token. For each player who chose secrets, you and that player each draw a card."),
    )
}
