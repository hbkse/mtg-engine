use crate::helpers::*;
use crate::ids::PALLIMUD;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Pallimud: As this creature enters, choose an opponent.
// Pallimud's power is equal to the number of tapped lands the chosen player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PALLIMUD, "Pallimud", "{2}{R}", &["Beast"], 0, 3)
        .star_pt(true, false)
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .tapped(true)
                        .controlled_by(ControllerFilter::ChosenPlayer),
                ),
                toughness: Amount::Fixed(3),
            },
        ))
}
