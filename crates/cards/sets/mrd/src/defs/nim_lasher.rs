use crate::helpers::*;
use crate::ids::NIM_LASHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Nim Lasher: This creature gets +1/+0 for each artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIM_LASHER, "Nim Lasher", "{2}{B}", &["Zombie"], 1, 1).with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: artifacts_you_control(),
            toughness: Amount::Fixed(0),
        }),
    )
}
