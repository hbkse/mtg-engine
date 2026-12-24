use crate::ids::RAZOR_HIPPOGRIFF;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Razor Hippogriff: Flying
// When this creature enters, return target artifact card from your graveyard to your hand. You gain life equal to that card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZOR_HIPPOGRIFF,
        "Razor Hippogriff",
        "{3}{W}{W}",
        &["Hippogriff"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Artifact),
            )],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        )
        .with_text("When this creature enters, return target artifact card from your graveyard to your hand. You gain life equal to that card's mana value."),
    )
}
