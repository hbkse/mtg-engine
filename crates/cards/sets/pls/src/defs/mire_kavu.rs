use crate::helpers::*;
use crate::ids::MIRE_KAVU;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Mire Kavu: This creature gets +1/+1 as long as you control a Swamp.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRE_KAVU, "Mire Kavu", "{3}{R}", &["Kavu"], 3, 2).with_ability(
        self_static(
            control_at_least(ObjectFilter::permanent().subtype("Swamp"), 1),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ),
    )
}
