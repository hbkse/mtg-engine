use crate::helpers::*;
use crate::ids::MOLDGRAF_SCAVENGER;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Moldgraf Scavenger: Delirium — This creature gets +3/+0 as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLDGRAF_SCAVENGER,
        "Moldgraf Scavenger",
        "{1}{G}",
        &["Fungus"],
        0,
        4,
    )
    .with_ability(self_static(
        delirium(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
}
