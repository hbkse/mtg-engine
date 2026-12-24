use crate::helpers::*;
use crate::ids::ARMORY_MICE;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Armory Mice: Celebration — This creature gets +0/+2 as long as two or more nonland permanents entered the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARMORY_MICE, "Armory Mice", "{1}{W}", &["Mouse"], 3, 1).with_ability(
        self_static(
            celebration(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(2),
            },
        ),
    )
}
