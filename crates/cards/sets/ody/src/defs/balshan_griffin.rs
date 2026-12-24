use crate::helpers::*;
use crate::ids::BALSHAN_GRIFFIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Balshan Griffin: Flying
// {1}{U}, Discard a card: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALSHAN_GRIFFIN,
        "Balshan Griffin",
        "{3}{U}{U}",
        &["Griffin"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::DiscardCard],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{1}{U}, Discard a card: Return this creature to its owner's hand."),
    )
}
