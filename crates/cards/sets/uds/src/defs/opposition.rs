use crate::ids::OPPOSITION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Opposition: Tap an untapped creature you control: Tap target artifact, creature, or land.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OPPOSITION, "Opposition", "{2}{U}{U}").with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::creature().you_control(),
                1,
            )],
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[Artifact, Creature, Land]),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Tap an untapped creature you control: Tap target artifact, creature, or land."),
    )
}
