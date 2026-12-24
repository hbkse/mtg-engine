use crate::helpers::*;
use crate::ids::NIAMBI_ESTEEMED_SPEAKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Niambi, Esteemed Speaker: Flash
// When Niambi enters, you may return another target creature you control to its owner's hand. If you do, you gain life equal to that creature's mana value.
// {1}{W}{U}, {T}, Discard a legendary card: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIAMBI_ESTEEMED_SPEAKER,
        "Niambi, Esteemed Speaker",
        "{W}{U}",
        &["Human", "Cleric"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Target(0)),
                    // Its mana value as it last existed (608.2h).
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::ManaValue,
                        },
                    },
                ])),
            },
        )
        .with_text("When Niambi enters, you may return another target creature you control to its owner's hand. If you do, you gain life equal to that creature's mana value."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{W}{U}"),
                Cost::Tap,
                Cost::DiscardMatching(
                    ObjectFilter::card_in_hand().supertype(Supertype::Legendary),
                ),
            ],
            vec![],
            Effect::draw(2),
        )
        .with_text("{1}{W}{U}, {T}, Discard a legendary card: Draw two cards."),
    )
}
