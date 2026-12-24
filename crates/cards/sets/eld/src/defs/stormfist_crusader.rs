use crate::helpers::*;
use crate::ids::STORMFIST_CRUSADER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Stormfist Crusader: Menace
// At the beginning of your upkeep, each player draws a card and loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMFIST_CRUSADER,
        "Stormfist Crusader",
        "{B}{R}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(1),
                },
                lose(1, PlayerRef::EachPlayer),
            ]),
        )
        .with_text("At the beginning of your upkeep, each player draws a card and loses 1 life."),
    )
}
