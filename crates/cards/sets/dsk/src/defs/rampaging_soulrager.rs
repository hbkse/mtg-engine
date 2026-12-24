use crate::helpers::*;
use crate::ids::RAMPAGING_SOULRAGER;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rampaging Soulrager: This creature gets +3/+0 as long as there are two or more unlocked doors among Rooms you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPAGING_SOULRAGER,
        "Rampaging Soulrager",
        "{2}{R}",
        &["Spirit"],
        1,
        4,
    )
    // Rules 709.5c / 709.5j: the unlocked doors.
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().subtype("Room").you_control()),
                what: Aggregate::UnlockedDoors,
            },
            n: 2,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
}
