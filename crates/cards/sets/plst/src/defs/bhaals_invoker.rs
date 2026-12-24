use crate::helpers::*;
use crate::ids::BHAALS_INVOKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Bhaal's Invoker: Scorching Ray — {8}: This creature deals 4 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BHAALS_INVOKER,
        "Bhaal's Invoker",
        "{2}{R}",
        &["Dragon", "Shaman"],
        4,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{8}")], vec![], damage_each_opponent(4))
            .with_text("Scorching Ray — {8}: This creature deals 4 damage to each opponent."),
    )
}
