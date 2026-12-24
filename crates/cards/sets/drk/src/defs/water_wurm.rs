use crate::helpers::*;
use crate::ids::WATER_WURM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Water Wurm: This creature gets +0/+1 as long as an opponent controls an Island.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WATER_WURM, "Water Wurm", "{U}", &["Wurm"], 1, 1).with_ability(
        Ability::as_long_as(
            one_exists(
                ObjectFilter::permanent()
                    .subtype("Island")
                    .opponent_controls(),
            ),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(1),
            },
        ),
    )
}
