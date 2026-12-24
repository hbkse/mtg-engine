use crate::helpers::*;
use crate::ids::PLATYPUS_BEAR;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Platypus-Bear: Defender
// When this creature enters, mill two cards. (Put the top two cards of your library into your graveyard.)
// As long as there is a Lesson card in your graveyard, this creature can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLATYPUS_BEAR,
        "Platypus-Bear",
        "{1}{G/U}",
        &["Platypus", "Bear"],
        2,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(2),
        })
        .with_text("When this creature enters, mill two cards."),
    )
    .with_ability(Ability::as_long_as(
        lessons(1),
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
