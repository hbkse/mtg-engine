use crate::helpers::*;
use crate::ids::HAUNTING_APPARITION;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Haunting Apparition: Flying
// As this creature enters, choose an opponent.
// Haunting Apparition's power is equal to 1 plus the number of green creature cards in the chosen player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAUNTING_APPARITION,
        "Haunting Apparition",
        "{1}{U}{B}",
        &["Spirit"],
        0,
        2,
    )
    .star_pt(true, false)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Plus(
                Box::new(count(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .color(Color::Green)
                        .owned_by(ControllerFilter::ChosenPlayer),
                )),
                1,
            ),
            toughness: Amount::Fixed(2),
        },
    ))
}
