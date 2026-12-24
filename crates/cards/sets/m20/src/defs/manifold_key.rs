use crate::helpers::*;
use crate::ids::MANIFOLD_KEY;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Manifold Key: {1}, {T}: Untap another target artifact.
// {3}, {T}: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MANIFOLD_KEY, "Manifold Key", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(Artifact).other(),
                )],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("{1}, {T}: Untap another target artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text("{3}, {T}: Target creature can't be blocked this turn."),
        )
}
