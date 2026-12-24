use crate::helpers::*;
use crate::ids::GRAY_HARBOR_MERFOLK;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Gray Harbor Merfolk: This creature can't be blocked.
// This creature gets +2/+0 as long as you control a commander that's a creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAY_HARBOR_MERFOLK,
        "Gray Harbor Merfolk",
        "{1}{U}",
        &["Merfolk", "Rogue"],
        0,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(self_static(
        you_control_one(creature_or_planeswalker().commander()),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
