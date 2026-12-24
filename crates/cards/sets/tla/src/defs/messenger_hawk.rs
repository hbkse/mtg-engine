use crate::helpers::*;
use crate::ids::MESSENGER_HAWK;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Messenger Hawk: Flying
// When this creature enters, create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// This creature gets +2/+0 as long as you've drawn two or more cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MESSENGER_HAWK,
        "Messenger Hawk",
        "{2}{U/B}",
        &["Bird", "Scout"],
        1,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(create_clue())
            .with_text("When this creature enters, create a Clue token."),
    )
    .with_ability(Ability::as_long_as(
        drawn_two_this_turn(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
