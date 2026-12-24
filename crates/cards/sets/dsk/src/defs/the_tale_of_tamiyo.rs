use crate::ids::THE_TALE_OF_TAMIYO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// The Tale of Tamiyo: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III — Mill two cards. If two cards that share a card type were milled this way, draw a card and repeat this process.
// IV — Exile any number of target instant, sorcery, and/or Tamiyo planeswalker cards from your graveyard. Copy them. You may cast any number of the copies.
pub fn card() -> CardDefinition {
    // Rules 205.2a / 608.2c: the two cards this round milled (tracked, so
    // the card drawn doesn't replace them) share a card type.
    let shared = Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("milled")),
            ),
            what: Aggregate::GreatestNumberSharingACardType,
        },
        n: 2,
    };
    CardDefinition::saga(THE_TALE_OF_TAMIYO, "The Tale of Tamiyo", "{2}{U}")
        .legendary()
        .with_ability(
            Ability::chapter(
                &[1, 2, 3],
                vec![],
                Effect::RepeatWhile {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Mill {
                            player: PlayerRef::Controller,
                            count: Amount::Fixed(2),
                        }.named("milled"),
                        Effect::when(shared.clone(), Effect::draw(1)),
                    ])),
                    condition: shared,
                },
            )
            .with_text("I, II, III — Mill two cards. If two cards that share a card type were milled this way, draw a card and repeat this process."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_own().any_of(vec![
                        ObjectFilter::card_in_graveyard()
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                        ObjectFilter::card_in_graveyard()
                            .with(Predicate::Type(vec![CardType::Planeswalker]))
                            .subtype("Tamiyo"),
                    ]),
                )
                .any_number()],
                // Rule 707.12: the copies are cast paying their costs.
                Effect::seq(vec![
                    Effect::exile(Objects::EachTarget).named("exiled"),
                    Effect::cast_copies_paying(Objects::named("exiled")),
                ]),
            )
            .with_text("IV — Exile any number of target instant, sorcery, and/or Tamiyo planeswalker cards from your graveyard. Copy them. You may cast any number of the copies."),
        )
}
