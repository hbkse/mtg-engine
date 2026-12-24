use crate::helpers::*;
use crate::ids::BASKING_CAPYBARA;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Basking Capybara: Descend 4 — This creature gets +3/+0 as long as there are four or more permanent cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASKING_CAPYBARA,
        "Basking Capybara",
        "{1}{G}",
        &["Capybara"],
        1,
        3,
    )
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: count(permanent_card(FilterZone::Graveyard).you_control()),
            n: 4,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
}
