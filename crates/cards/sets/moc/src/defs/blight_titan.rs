use crate::helpers::*;
use crate::ids::BLIGHT_TITAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Blight Titan: Deathtouch
// Whenever this creature enters or attacks, mill two cards, then incubate X, where X is the number of creature cards in your graveyard. (Create an Incubator token with X +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIGHT_TITAN,
        "Blight Titan",
        "{4}{B}{B}",
        &["Phyrexian", "Giant"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                },
                Effect::incubate(count(creature_card_in_your_graveyard())),
            ]),
        )
        .with_text("Whenever this creature enters or attacks, mill two cards, then incubate X, where X is the number of creature cards in your graveyard."),
    )
}
