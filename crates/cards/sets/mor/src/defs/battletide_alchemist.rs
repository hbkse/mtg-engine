use crate::helpers::*;
use crate::ids::BATTLETIDE_ALCHEMIST;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Battletide Alchemist: If a source would deal damage to a player, you may prevent X of that damage, where X is the number of Clerics you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLETIDE_ALCHEMIST,
        "Battletide Alchemist",
        "{3}{W}{W}",
        &["Kithkin", "Cleric"],
        3,
        4,
    )
    // Rules 615.10 / 615.1 / 616.1: you choose for each damage event to
    // each player whether X of it is prevented, X counted then.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: None,
        to_player: Some(Who::Any),
        from: Some(ObjectFilter::in_zone(FilterZone::Any)),
        amount: PreventionAmount::N(count(
            ObjectFilter::permanent().you_control().subtype("Cleric"),
        ))
        .optional(),
        then: None,
    }))
}
