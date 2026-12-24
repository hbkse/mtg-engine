use crate::helpers::*;
use crate::ids::SERPENTINE_SPIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Serpentine Spike: Devoid (This card has no color.)
// Serpentine Spike deals 2 damage to target creature, 3 damage to another target creature, and 4 damage to a third target creature. If a creature dealt damage this way would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SERPENTINE_SPIKE, "Serpentine Spike", "{5}{R}{R}")
        .devoid()
        .spell(
            vec![
                TargetSpec::creature(),
                TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
                TargetSpec::object(
                    ObjectFilter::creature()
                        .other_than_target(0)
                        .other_than_target(1),
                ),
            ],
            Effect::seq(vec![
                Effect::damage(2, 0),
                Effect::damage(3, 1),
                Effect::damage(4, 2),
                exile_instead_of_dying(0),
                exile_instead_of_dying(1),
                exile_instead_of_dying(2),
            ]),
        )
}
