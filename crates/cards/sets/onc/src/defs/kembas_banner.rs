use crate::helpers::*;
use crate::ids::KEMBAS_BANNER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kemba's Banner: For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)
// Equipped creature gets +1/+1 for each creature you control.
// Equip {2}{W}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(KEMBAS_BANNER, "Kemba's Banner", "{3}{W}", "{2}{W}")
        .with_ability(for_mirrodin())
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: count(creatures_you_control()),
            toughness: count(creatures_you_control()),
        }))
}
