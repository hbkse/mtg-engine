use crate::helpers::*;
use crate::ids::GHALMAS_WARDEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ghalma's Warden: Metalcraft — This creature gets +2/+2 as long as you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHALMAS_WARDEN,
        "Ghalma's Warden",
        "{3}{W}",
        &["Elephant", "Soldier"],
        2,
        4,
    )
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
