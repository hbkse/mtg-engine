use crate::helpers::*;
use crate::ids::FAE_OF_WISHES_GRANTED;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fae of Wishes: Flying
// {1}{U}, Discard two cards: Return this creature to its owner's hand.
// // Granted: You may reveal a noncreature card you own from outside the game and put it into your hand. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAE_OF_WISHES_GRANTED,
        "Fae of Wishes",
        "{1}{U}",
        &["Faerie", "Wizard"],
        1,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::DiscardCard, Cost::DiscardCard],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{1}{U}, Discard two cards: Return this creature to its owner's hand."),
    )
    .with_adventure(
        CardDefinition::sorcery(FAE_OF_WISHES_GRANTED, "Granted", "{3}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::from_outside_game_to_hand(
                    ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Creature),
                ),
            ),
    )
}
