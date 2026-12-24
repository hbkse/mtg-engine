use crate::helpers::*;
use crate::ids::SCRAP_COMPACTOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Scrap Compactor: {3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature.
// {6}, {T}, Sacrifice this artifact: Destroy target creature or Vehicle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCRAP_COMPACTOR, "Scrap Compactor", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::damage(3, 0),
            )
            .with_text("{3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{6}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(creature_or_vehicle())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{6}, {T}, Sacrifice this artifact: Destroy target creature or Vehicle."),
        )
}
