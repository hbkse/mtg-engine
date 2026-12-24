use crate::helpers::*;
use crate::ids::BONEHOARD_DRACOSAUR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bonehoard Dracosaur: Flying, first strike
// At the beginning of your upkeep, exile the top two cards of your library. You may play them this turn. If you exiled a land card this way, create a 3/1 red Dinosaur creature token. If you exiled a nonland card this way, create a Treasure token.
pub fn card() -> CardDefinition {
    // Rule 608.2c: "this way" is the cards just exiled.
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    CardDefinition::creature(
        BONEHOARD_DRACOSAUR,
        "Bonehoard Dracosaur",
        "{3}{R}{R}",
        &["Dinosaur", "Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(2)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(exiled().with_type(CardType::Land)),
                        n: 1,
                    },
                    Effect::create_tokens(token("lci", token_ids::DINOSAUR_3_1_RED), 1),
                ),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(exiled().not_type(CardType::Land)),
                        n: 1,
                    },
                    Effect::create_tokens(token("lci", token_ids::TREASURE), 1),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, exile the top two cards of your library. You may play them this turn. If you exiled a land card this way, create a 3/1 red Dinosaur creature token. If you exiled a nonland card this way, create a Treasure token."),
    )
}
