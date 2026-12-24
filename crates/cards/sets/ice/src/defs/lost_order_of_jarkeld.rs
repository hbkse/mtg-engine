use crate::helpers::*;
use crate::ids::LOST_ORDER_OF_JARKELD;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Lost Order of Jarkeld: As this creature enters, choose an opponent.
// Lost Order of Jarkeld's power and toughness are each equal to 1 plus the number of creatures the chosen player controls.
pub fn card() -> CardDefinition {
    let size = || {
        Amount::Plus(
            Box::new(count(
                ObjectFilter::creature().controlled_by(ControllerFilter::ChosenPlayer),
            )),
            1,
        )
    };
    CardDefinition::creature(
        LOST_ORDER_OF_JARKELD,
        "Lost Order of Jarkeld",
        "{2}{W}{W}",
        &["Human", "Knight"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: size(),
            toughness: size(),
        },
    ))
}
