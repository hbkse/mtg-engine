use crate::helpers::*;
use crate::ids::THE_BIBLIOPLEX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// The Biblioplex: {T}: Add {C}.
// {2}, {T}: Look at the top card of your library. If it's an instant or sorcery card, you may reveal it and put it into your hand. If you don't put the card into your hand, you may put it into your graveyard. Activate only if you have exactly zero or seven cards in hand.
pub fn card() -> CardDefinition {
    let hand = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
        what: mtg_engine_core::effect::Aggregate::Count,
    };
    CardDefinition::land(THE_BIBLIOPLEX, "The Biblioplex")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(1),
                        filter: instant_or_sorcery_library(),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    // "If you don't put the card into your hand".
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::named("taken"),
                            n: 0,
                        },
                        Effect::Optional {
                            effect: Box::new(Effect::PutIntoGraveyard(Objects::TopOfLibrary {
                                of: PlayerRef::Controller,
                                count: Box::new(Amount::Fixed(1)),
                            })),
                        },
                    ),
                ]),
                false,
                false,
                Some(Condition::Any(vec![
                    Condition::AmountEquals {
                        amount: hand(),
                        n: 0,
                    },
                    Condition::AmountEquals {
                        amount: hand(),
                        n: 7,
                    },
                ])),
            )
            .with_text("{2}, {T}: Look at the top card of your library. If it's an instant or sorcery card, you may reveal it and put it into your hand. If you don't put the card into your hand, you may put it into your graveyard. Activate only if you have exactly zero or seven cards in hand."),
        )
}

fn instant_or_sorcery_library() -> ObjectFilter {
    ObjectFilter::card_in_library().any_type(&[
        mtg_engine_core::card::CardType::Instant,
        mtg_engine_core::card::CardType::Sorcery,
    ])
}
