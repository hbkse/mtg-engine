use crate::helpers::*;
use crate::ids::TERSA_LIGHTSHATTER;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tersa Lightshatter: Haste
// When Tersa Lightshatter enters, discard up to two cards, then draw that many cards.
// Whenever Tersa Lightshatter attacks, if there are seven or more cards in your graveyard, exile a card at random from your graveyard. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERSA_LIGHTSHATTER,
        "Tersa Lightshatter",
        "{2}{R}",
        &["Orc", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::DiscardAnyNumber {
                player: PlayerRef::Controller,
                max: Some(Amount::Fixed(2)),
            }.named("discarded"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("discarded"),
            },
        ]))
        .with_text("When Tersa Lightshatter enters, discard up to two cards, then draw that many cards."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_graveyard().you_own()),
                n: 7,
            },
            vec![],
            Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                    filter: ObjectFilter::card_in_graveyard(),
                    count: 1,
                }.named("chosen"),
                Effect::exile(Objects::named("chosen")).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("Whenever Tersa Lightshatter attacks, if there are seven or more cards in your graveyard, exile a card at random from your graveyard. You may play that card this turn."),
    )
}
