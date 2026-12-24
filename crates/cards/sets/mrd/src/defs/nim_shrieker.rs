use crate::helpers::*;
use crate::ids::NIM_SHRIEKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Nim Shrieker: Flying
// This creature gets +1/+0 for each artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIM_SHRIEKER, "Nim Shrieker", "{3}{B}", &["Zombie"], 0, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: artifacts_you_control(),
            toughness: Amount::Fixed(0),
        }))
}
