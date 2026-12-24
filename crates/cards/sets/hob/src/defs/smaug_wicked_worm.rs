use crate::helpers::*;
use crate::ids::SMAUG_WICKED_WORM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Smaug, Wicked Worm: Flying
// When Smaug enters, create X tapped Treasure tokens, where X is the number of artifacts your opponents control.
// Whenever you cast a spell, if mana from a Treasure was spent to cast it, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMAUG_WICKED_WORM,
        "Smaug, Wicked Worm",
        "{3}{B}{R}",
        &["Dragon"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("hob", token_ids::TREASURE)),
            count: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            ),
            tapped: true,
            counters: vec![],
            attached_to: None,
        })
        .with_text("When Smaug enters, create X tapped Treasure tokens, where X is the number of artifacts your opponents control."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast(ObjectFilter::spell()),
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaFromSourcesSpentToCast(
                        ObjectFilter::permanent().subtype("Treasure"),
                    ),
                },
                n: 1,
            },
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever you cast a spell, if mana from a Treasure was spent to cast it, you draw a card and lose 1 life."),
    )
}
