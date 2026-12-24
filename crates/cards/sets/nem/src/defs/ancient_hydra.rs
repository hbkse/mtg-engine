use crate::helpers::*;
use crate::ids::ANCIENT_HYDRA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Ancient Hydra: Fading 5 (This creature enters with five fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
// {1}, Remove a fade counter from this creature: It deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANCIENT_HYDRA, "Ancient Hydra", "{4}{R}", &["Hydra"], 5, 1)
        .fading(5)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::RemoveCounters {
                        counter: CounterKind::fade(),
                        count: 1,
                    },
                ],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text(
                "{1}, Remove a fade counter from this creature: It deals 1 damage to any target.",
            ),
        )
}
