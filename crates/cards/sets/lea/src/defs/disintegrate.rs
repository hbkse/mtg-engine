use crate::helpers::*;
use crate::ids::DISINTEGRATE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Disintegrate: Disintegrate deals X damage to any target. If it's a creature, it can't be regenerated this turn, and if it would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISINTEGRATE, "Disintegrate", "{X}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature(),
                },
                Effect::seq(vec![
                    Effect::restrict(Objects::Target(0), Restriction::CantBeRegenerated),
                    exile_instead_of_dying(0),
                ]),
            ),
        ]),
    )
}
