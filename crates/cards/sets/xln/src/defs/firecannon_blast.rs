use crate::ids::FIRECANNON_BLAST;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Firecannon Blast: Firecannon Blast deals 3 damage to target creature.
// Raid — Firecannon Blast deals 6 damage instead if you attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIRECANNON_BLAST, "Firecannon Blast", "{1}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::you_attacked_this_turn(),
            Effect::damage(6, 0),
            Effect::damage(3, 0),
        ),
    )
}
