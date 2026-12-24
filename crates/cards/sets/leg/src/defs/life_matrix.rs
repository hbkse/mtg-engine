use crate::helpers::*;
use crate::ids::LIFE_MATRIX;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Life Matrix: {4}, {T}: Put a matrix counter on target creature and that creature gains "Remove a matrix counter from this creature: Regenerate this creature." Activate only during your upkeep.
pub fn card() -> CardDefinition {
    let regenerate = Ability::activated(
        vec![Cost::RemoveCounters {
            counter: named("matrix"),
            count: 1,
        }],
        vec![],
        Effect::regenerate(Objects::This),
    )
    .with_text("Remove a matrix counter from this creature: Regenerate this creature.");
    CardDefinition::artifact(LIFE_MATRIX, "Life Matrix", "{4}") .with_ability(Ability::Activated(ActivatedAbility { condition: Some(Condition::All(vec![Condition::YourTurn, Condition::DuringStep(Step::Upkeep)])), ..ActivatedAbility::new(vec![mana("{4}"), Cost::Tap], vec![TargetSpec::creature()], Effect::seq(vec![put_counters(Objects::Target(0), named("matrix"), 1), Effect::Continuous{what:Objects::Target(0), kind:ContinuousEffectKind::GainAbility(Box::new(regenerate)), until_end_of_turn:false}])) }).with_text("{4}, {T}: Put a matrix counter on target creature and that creature gains \"Remove a matrix counter from this creature: Regenerate this creature.\" Activate only during your upkeep."))
}
