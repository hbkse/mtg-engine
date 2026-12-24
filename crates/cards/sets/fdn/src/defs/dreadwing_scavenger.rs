use crate::helpers::*;
use crate::ids::DREADWING_SCAVENGER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dreadwing Scavenger: Flying. Whenever this creature enters or attacks, draw a card, then discard a card. Threshold — This creature gets +1/+1 and has deathtouch as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREADWING_SCAVENGER,
        "Dreadwing Scavenger",
        "{1}{U}{B}",
        &["Nightmare", "Bird"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
            },
        ]))
        .with_text("Whenever this creature enters or attacks, draw a card, then discard a card."),
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::draw(1),
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
            },
        ]))
        .with_text("Whenever this creature enters or attacks, draw a card, then discard a card."),
    )
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Deathtouch)),
        },
    ))
}
