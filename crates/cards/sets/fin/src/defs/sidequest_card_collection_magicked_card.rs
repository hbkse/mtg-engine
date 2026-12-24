use crate::helpers::*;
use crate::ids::SIDEQUEST_CARD_COLLECTION_MAGICKED_CARD;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::turn::Step;

// Sidequest: Card Collection: When this enchantment enters, draw three cards, then discard two cards.
// At the beginning of your end step, if eight or more cards are in your graveyard, transform this enchantment.
// // Magicked Card: Flying
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        SIDEQUEST_CARD_COLLECTION_MAGICKED_CARD,
        "Sidequest: Card Collection",
        "{3}{U}",
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![Effect::draw(3), discard(2)]))
            .with_text("When this enchantment enters, draw three cards, then discard two cards."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            Condition::AmountAtLeast {
                amount: count(mtg_engine_core::target::ObjectFilter::card_in_graveyard().you_own()),
                n: 8,
            },
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of your end step, if eight or more cards are in your graveyard, transform this enchantment."),
    )
    .with_back_face(
        CardDefinition::artifact(
            SIDEQUEST_CARD_COLLECTION_MAGICKED_CARD,
            "Magicked Card",
            "",
        )
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        // Rule 204: its color indicator.
        .with_color_indicator(&[Color::Blue])
        .with_keywords(&[Flying])
        .with_ability(mtg_engine_core::ability::Ability::crew(1)),
    )
}
