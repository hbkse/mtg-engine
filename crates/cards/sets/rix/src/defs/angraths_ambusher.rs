use crate::helpers::*;
use crate::ids::ANGRATHS_AMBUSHER;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Angrath's Ambusher: This creature gets +2/+0 as long as you control an Angrath planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGRATHS_AMBUSHER,
        "Angrath's Ambusher",
        "{2}{B}",
        &["Orc", "Pirate"],
        2,
        3,
    )
    .with_ability(self_static(
        you_control_one(planeswalker().subtype("Angrath")),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
