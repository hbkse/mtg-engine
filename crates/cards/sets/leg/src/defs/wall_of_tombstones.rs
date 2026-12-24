use crate::helpers::*;
use crate::ids::WALL_OF_TOMBSTONES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Wall of Tombstones: Defender
// At the beginning of your upkeep, this creature's base toughness becomes equal to 1 plus the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_TOMBSTONES,
        "Wall of Tombstones",
        "{1}{B}",
        &["Wall"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::SetBasePowerToughness {
                what: Objects::This,
                power: None,
                toughness: Some(Amount::Plus(
                    Box::new(count(creature_card_in_your_graveyard())),
                    1,
                )),
                until_end_of_turn: false,
            },
        )
        .with_text("At the beginning of your upkeep, this creature's base toughness becomes equal to 1 plus the number of creature cards in your graveyard."),
    )
}
