use crate::ids::PLANETARY_BOMBARDMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Planetary Bombardment: Planetary Bombardment deals 2 damage to target creature. Planetary Bombardment deals 4 damage to that creature instead if a creature died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLANETARY_BOMBARDMENT, "Planetary Bombardment", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::creature_died_this_turn(),
            Effect::damage(4, 0),
            Effect::damage(2, 0),
        ),
    )
}
