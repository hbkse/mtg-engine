use crate::ids::BRIMSTONE_VOLLEY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Brimstone Volley: Brimstone Volley deals 3 damage to any target.
// Morbid — Brimstone Volley deals 5 damage instead if a creature died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRIMSTONE_VOLLEY, "Brimstone Volley", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::if_else(
            Condition::creature_died_this_turn(),
            Effect::damage(5, 0),
            Effect::damage(3, 0),
        ),
    )
}
