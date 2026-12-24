use crate::helpers::*;
use crate::ids::VIVIENS_CROCODILE;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Vivien's Crocodile: This creature gets +1/+1 as long as you control a Vivien planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIVIENS_CROCODILE,
        "Vivien's Crocodile",
        "{2}{G}",
        &["Crocodile", "Spirit"],
        3,
        3,
    )
    .with_ability(self_static(
        you_control_one(planeswalker().subtype("Vivien").you_control()),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
