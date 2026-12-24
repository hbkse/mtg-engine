use crate::ids::TURN_TO_SLAG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Turn to Slag: Turn to Slag deals 5 damage to target creature. Destroy all Equipment attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TURN_TO_SLAG, "Turn to Slag", "{3}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(5, 0),
            // Rule 301.5: Equipment attached to the target creature.
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .subtype("Equipment")
                    .attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
            )),
        ]),
    )
}
