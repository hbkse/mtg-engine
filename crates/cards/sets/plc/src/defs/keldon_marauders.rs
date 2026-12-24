use crate::ids::KELDON_MARAUDERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Keldon Marauders: Vanishing 2 (This creature enters with two time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// When this creature enters or leaves the battlefield, it deals 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KELDON_MARAUDERS,
        "Keldon Marauders",
        "{1}{R}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .vanishing(Some(2))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_leaves()]),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(1, 0),
        )
        .with_text("When this creature enters or leaves the battlefield, it deals 1 damage to target player or planeswalker."),
    )
}
