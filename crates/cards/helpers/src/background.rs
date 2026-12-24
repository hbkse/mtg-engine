//! Backgrounds: legendary enchantments whose abilities are about "commander
//! creatures you own" (rule 903.3, `Predicate::Commander`).

use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, OracleId};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

/// A Background: "Legendary Enchantment — Background".
pub fn background(id: OracleId, name: &str, cost: &str) -> CardDefinition {
    CardDefinition::enchantment(id, name, cost)
        .legendary()
        .with_subtypes(&["Background"])
}

/// "Commander creatures you own": on the battlefield, whoever controls them.
pub fn commander_creatures_you_own() -> ObjectFilter {
    ObjectFilter::creature()
        .commander()
        .owned_by(ControllerFilter::You)
}

/// "Commander creatures you own have [ability]".
pub fn commander_creatures_have(ability: Ability) -> Ability {
    Ability::Static(StaticAbility::GrantAbility {
        filter: commander_creatures_you_own(),
        ability: Box::new(ability),
    })
}
