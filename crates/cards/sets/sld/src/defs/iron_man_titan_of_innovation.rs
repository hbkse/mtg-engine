use crate::helpers::*;
use crate::ids::IRON_MAN_TITAN_OF_INNOVATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::ObjectFilter;

// Iron Man, Titan of Innovation: Flying, haste
// Genius Industrialist — Whenever Iron Man attacks, create a Treasure token, then you may sacrifice a noncreature artifact. If you do, search your library for an artifact card with mana value equal to 1 plus the sacrificed artifact's mana value, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRON_MAN_TITAN_OF_INNOVATION, "Iron Man, Titan of Innovation", "{3}{U}{R}", &["Human", "Hero"], 4, 4)
        .legendary()
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::create_tokens(token("msh", token_ids::TREASURE), 1),
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .not_type(CardType::Creature)
                            .you_control(),
                    },
                    // Rule 608.2h: the sacrificed artifact's mana value as
                    // it last existed.
                    then: Some(Box::new(Effect::search_library(
                        ObjectFilter::card_in_library()
                            .with_type(CardType::Artifact)
                            .mana_value_amount(Amount::Plus(
                                Box::new(Amount::Quantity {
                                    of: Objects::named("paid"),
                                    what: Quantity::ManaValue,
                                }),
                                1,
                            )),
                        1,
                        CardDestination::BattlefieldTapped,
                    ))),
                    otherwise: None,
                },
            ]))
            .with_text("Genius Industrialist — Whenever Iron Man attacks, create a Treasure token, then you may sacrifice a noncreature artifact. If you do, search your library for an artifact card with mana value equal to 1 plus the sacrificed artifact's mana value, put it onto the battlefield tapped, then shuffle."),
        )
}
