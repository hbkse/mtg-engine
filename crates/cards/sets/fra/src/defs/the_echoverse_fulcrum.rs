use crate::helpers::*;
use crate::ids::THE_ECHOVERSE_FULCRUM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Echoverse Fulcrum: When The Echoverse Fulcrum enters, draw a card, then discard a card. {5}, {T}, Exile The Echoverse Fulcrum: Destroy all creatures. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_ECHOVERSE_FULCRUM, "The Echoverse Fulcrum", "{2}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::draw(1),
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
                },
            ]))
            .with_text("When The Echoverse Fulcrum enters, draw a card, then discard a card."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{5}"), Cost::Tap, Cost::ExileThis],
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            )
            .with_text("{5}, {T}, Exile The Echoverse Fulcrum: Destroy all creatures. Activate only as a sorcery."),
        )
}
