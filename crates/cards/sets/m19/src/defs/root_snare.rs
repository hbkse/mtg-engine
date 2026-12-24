use crate::ids::ROOT_SNARE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Root Snare: Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROOT_SNARE, "Root Snare", "{1}{G}").spell(
        vec![],
        // Rules 615.1a, 611.2c: a prevention effect for the rest of the
        // turn, covering creatures that arrive later too.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: None,
            from: None,
            amount: Default::default(),
            then: None,
        })]),
    )
}
