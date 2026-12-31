use crate::ids::YOTIAN_TACTICIAN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Yotian Tactician: Other Soldiers you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOTIAN_TACTICIAN,
        "Yotian Tactician",
        "{2}{W}{U}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::permanent()
            .subtype("Soldier")
            .you_control()
            .other(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    }))
}
