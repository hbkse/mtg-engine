use crate::helpers::*;
use crate::ids::FRILLED_CAVE_WURM;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Frilled Cave-Wurm: Descend 4 — This creature gets +2/+0 as long as there are four or more permanent cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRILLED_CAVE_WURM,
        "Frilled Cave-Wurm",
        "{3}{U}",
        &["Salamander", "Wurm"],
        2,
        5,
    )
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: count(permanent_card(FilterZone::Graveyard).you_control()),
            n: 4,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
