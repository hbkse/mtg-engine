use crate::helpers::*;
use crate::ids::THE_CREATION_OF_AVACYN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// The Creation of Avacyn: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Search your library for a card, exile it face down, then shuffle.
// II — Turn the exiled card face up. If it's a creature card, you lose life equal to its mana value.
// III — You may put the exiled card onto the battlefield if it's a creature card. If you don't put it onto the battlefield, put it into its owner's hand.
pub fn card() -> CardDefinition {
    // Rules 607.2a / 607.3: the cards chapter I exiled, each of them if
    // there are several. One still face down has no characteristics (406.3).
    let a_creature_card = || Condition::Matches {
        what: Objects::ExiledWithThis,
        filter: ObjectFilter::card_in_exile().with_type(CardType::Creature),
    };
    CardDefinition::saga(THE_CREATION_OF_AVACYN, "The Creation of Avacyn", "{1}{B}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    Effect::search_library(
                        ObjectFilter::card_in_library(),
                        1,
                        CardDestination::Stay,
                    )
                    .without_shuffle()
                    .named("found"),
                    Effect::ExileFaceDownWithSource(Objects::named("found")),
                    Effect::Shuffle {
                        player: PlayerRef::Controller,
                    },
                ]),
            )
            .with_text("I — Search your library for a card, exile it face down, then shuffle."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![
                    Effect::TurnFaceUp(Objects::ExiledWithThis),
                    Effect::when(
                        a_creature_card(),
                        Effect::LoseLife {
                            player: PlayerRef::Controller,
                            amount: Amount::Aggregate {
                                over: Objects::ExiledWithThis,
                                what: Aggregate::TotalManaValue,
                            },
                        },
                    ),
                ]),
            )
            .with_text("II — Turn the exiled card face up. If it's a creature card, you lose life equal to its mana value."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    // With several cards, all that are permanent cards or
                    // none (the card's ruling).
                    Effect::when(
                        a_creature_card(),
                        Effect::Optional {
                            effect: Box::new(Effect::put_onto_battlefield(Objects::Matching(
                                permanent_card(FilterZone::Exile).among(Objects::ExiledWithThis),
                            ))),
                        },
                    ),
                    // Those still in exile.
                    Effect::ReturnToHand(Objects::ExiledWithThis),
                ]),
            )
            .with_text("III — You may put the exiled card onto the battlefield if it's a creature card. If you don't put it onto the battlefield, put it into its owner's hand."),
        )
}
