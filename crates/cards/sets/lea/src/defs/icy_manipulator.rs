use crate::helpers::*;
use crate::ids::ICY_MANIPULATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Icy Manipulator: {1}, {T}: Tap target artifact, creature, or land.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ICY_MANIPULATOR, "Icy Manipulator", "{4}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[Artifact, Creature, Land]),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}, {T}: Tap target artifact, creature, or land."),
    )
}
