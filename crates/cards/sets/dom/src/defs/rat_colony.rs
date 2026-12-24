use crate::helpers::*;
use crate::ids::RAT_COLONY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Rat Colony: This creature gets +1/+0 for each other Rat you control.
// A deck can have any number of cards named Rat Colony.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAT_COLONY, "Rat Colony", "{1}{B}", &["Rat"], 2, 1).with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: count(
                ObjectFilter::permanent()
                    .subtype("Rat")
                    .you_control()
                    .other(),
            ),
            toughness: Amount::Fixed(0),
        }),
    )
}
