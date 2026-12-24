use crate::helpers::*;
use crate::ids::PATRIOT_YOUNG_AVENGER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Patriot, Young Avenger: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// As long as Patriot is equipped, other creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATRIOT_YOUNG_AVENGER,
        "Patriot, Young Avenger",
        "{2}{R/W}",
        &["Human", "Hero"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::prowess())
    .with_ability(while_equipped(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().other(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(0),
    }))
}
