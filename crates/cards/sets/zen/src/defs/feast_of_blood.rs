use crate::helpers::*;
use crate::ids::FEAST_OF_BLOOD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Feast of Blood: Cast this spell only if you control two or more Vampires.
// Destroy target creature. You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FEAST_OF_BLOOD, "Feast of Blood", "{1}{B}")
        .with_ability(Ability::CastOnly(Condition::AmountAtLeast {
            amount: count(ObjectFilter::permanent().subtype("Vampire").you_control()),
            n: 2,
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::gain_life(4),
            ]),
        )
}
