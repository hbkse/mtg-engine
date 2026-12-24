use crate::helpers::*;
use crate::ids::BONECLUB_BERSERKER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Boneclub Berserker: This creature gets +2/+0 for each other Goblin you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONECLUB_BERSERKER,
        "Boneclub Berserker",
        "{3}{R}",
        &["Goblin", "Berserker"],
        2,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Goblin")
                    .other(),
            )),
            2,
        ),
        toughness: Amount::Fixed(0),
    }))
}
