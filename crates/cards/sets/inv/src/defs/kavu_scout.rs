use crate::helpers::*;
use crate::ids::KAVU_SCOUT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Kavu Scout: Domain — This creature gets +1/+0 for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAVU_SCOUT, "Kavu Scout", "{2}{R}", &["Kavu", "Scout"], 0, 2)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: domain(),
            toughness: Amount::Fixed(0),
        }))
}
