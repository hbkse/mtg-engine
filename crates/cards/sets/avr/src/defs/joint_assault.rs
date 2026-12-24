use crate::ids::JOINT_ASSAULT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Joint Assault: Target creature gets +2/+2 until end of turn. If it's paired with a creature, that creature also gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JOINT_ASSAULT, "Joint Assault", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            // Rule 702.95b: the creature it's paired with as this resolves.
            Effect::Pump {
                what: Objects::Matching(
                    ObjectFilter::creature()
                        .paired_with(ObjectFilter::creature().with(Predicate::IsTarget(0))),
                ),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ]),
    )
}
