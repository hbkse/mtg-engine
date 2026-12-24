use crate::helpers::*;
use crate::ids::FLAMECAST_WHEEL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Flamecast Wheel: {5}, {T}, Sacrifice this artifact: It deals 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FLAMECAST_WHEEL, "Flamecast Wheel", "{1}").with_ability(
        Ability::activated(
            vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::damage(3, 0),
        )
        .with_text("{5}, {T}, Sacrifice this artifact: It deals 3 damage to target creature."),
    )
}
