use crate::ids::RIVALS_DUEL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rivals' Duel: Choose two target creatures that share no creature types. Those creatures fight each other. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RIVALS_DUEL, "Rivals' Duel", "{3}{R}").spell(
        vec![
            // Rules 205.3m / 608.2b: checked again as it resolves.
            TargetSpec::creature().together(Together::ShareNo(SharedQuality::CreatureType)),
            TargetSpec::creature(),
        ],
        Effect::Fight {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    )
}
