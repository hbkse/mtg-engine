use crate::ids::SILHOUETTE;
use mtg_engine_core::ability::{PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Silhouette: Choose target creature. If a spell or ability that targets that creature would cause a source to deal damage to that creature this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SILHOUETTE, "Silhouette", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::rule_about(Objects::Target(0), |it| StaticAbility::Conditional {
            condition: Condition::ResolvingTargets(it.clone()),
            ability: Box::new(StaticAbility::Prevent {
                combat: None,
                to: Some(it),
                to_player: None,
                from: None,
                amount: PreventionAmount::All,
                then: None,
            }),
        }),
    )
}
