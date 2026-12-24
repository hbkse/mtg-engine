use crate::helpers::*;
use crate::ids::ARDENT_RECRUIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ardent Recruit: Metalcraft — This creature gets +2/+2 as long as you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARDENT_RECRUIT,
        "Ardent Recruit",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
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
