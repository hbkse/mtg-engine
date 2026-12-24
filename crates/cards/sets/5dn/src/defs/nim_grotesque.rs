use crate::helpers::*;
use crate::ids::NIM_GROTESQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Nim Grotesque: This creature gets +1/+0 for each artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIM_GROTESQUE, "Nim Grotesque", "{6}{B}", &["Zombie"], 3, 6)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: artifacts_you_control(),
            toughness: Amount::Fixed(0),
        }))
}
