use crate::helpers::*;
use crate::ids::NYXATHID;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Nyxathid: As this creature enters, choose an opponent.
// This creature gets -1/-1 for each card in the chosen player's hand.
pub fn card() -> CardDefinition {
    let minus = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::card_in_hand().controlled_by(ControllerFilter::ChosenPlayer),
            )),
            -1,
        )
    };
    CardDefinition::creature(NYXATHID, "Nyxathid", "{1}{B}{B}", &["Elemental"], 7, 7)
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: minus(),
            toughness: minus(),
        }))
}
