use crate::helpers::*;
use crate::ids::BLADEHOLD_WAR_WHIP;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bladehold War-Whip: For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)
// Equip abilities you activate of other Equipment cost {1} less to activate.
// Equipped creature has double strike.
// Equip {3}{R}{W}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        BLADEHOLD_WAR_WHIP,
        "Bladehold War-Whip",
        "{1}{R}{W}",
        "{3}{R}{W}",
    )
    .with_ability(for_mirrodin())
    .with_ability(Ability::Static(StaticAbility::EquipCostReduction {
        targeting: None,
        equipment: Some(ObjectFilter::permanent().subtype("Equipment").other()),
        amount: 1,
    }))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::DoubleStrike,
    ))
}
