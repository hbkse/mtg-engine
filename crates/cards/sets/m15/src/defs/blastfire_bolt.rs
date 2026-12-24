use crate::ids::BLASTFIRE_BOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Blastfire Bolt: Blastfire Bolt deals 5 damage to target creature. Destroy all Equipment attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLASTFIRE_BOLT, "Blastfire Bolt", "{5}{R}").spell(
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
