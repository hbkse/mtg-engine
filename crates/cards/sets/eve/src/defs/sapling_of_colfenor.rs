use crate::ids::SAPLING_OF_COLFENOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Sapling of Colfenor: Indestructible
// Whenever Sapling of Colfenor attacks, reveal the top card of your library. If it's a creature card, you gain life equal to that card's toughness, lose life equal to its power, then put it into your hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    let of_top = |what: Quantity| Amount::Quantity { of: top(), what };
    CardDefinition::creature(
        SAPLING_OF_COLFENOR,
        "Sapling of Colfenor",
        "{3}{B/G}{B/G}",
        &["Treefolk", "Shaman"],
        2,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                // Rule 608.2h: the card is in the library, so its printed
                // power and toughness count.
                Effect::when(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    },
                    Effect::seq(vec![
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: of_top(Quantity::Toughness),
                        },
                        Effect::LoseLife {
                            player: PlayerRef::Controller,
                            amount: of_top(Quantity::Power),
                        },
                        Effect::ReturnToHand(top()),
                    ]),
                ),
            ]),
        )
        .with_text("Whenever Sapling of Colfenor attacks, reveal the top card of your library. If it's a creature card, you gain life equal to that card's toughness, lose life equal to its power, then put it into your hand."),
    )
}
