use crate::ids::HOLY_DAY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Holy Day: Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOLY_DAY, "Holy Day", "{W}").spell(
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
