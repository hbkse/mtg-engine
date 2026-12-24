use crate::ids::TERRIFYING_PRESENCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Terrifying Presence: Prevent all combat damage that would be dealt by creatures other than target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TERRIFYING_PRESENCE, "Terrifying Presence", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        // Rules 615.1a, 611.2c: a prevention effect for the rest of the
        // turn, covering creatures that arrive later too; "target creature"
        // is the one chosen, fixed as it resolves (608.2h).
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: None,
            from: Some(ObjectFilter::creature().other_than_target(0)),
            amount: Default::default(),
            then: None,
        })]),
    )
}
