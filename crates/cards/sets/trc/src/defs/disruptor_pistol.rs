use crate::helpers::*;
use crate::ids::DISRUPTOR_PISTOL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Disruptor Pistol: {4}, {T}, Sacrifice this artifact: It deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DISRUPTOR_PISTOL, "Disruptor Pistol", "{2}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::damage(5, 0),
        )
        .with_text("{4}, {T}, Sacrifice this artifact: It deals 5 damage to target creature."),
    )
}
