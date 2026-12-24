use crate::ids::DARKNESS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Darkness: Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARKNESS, "Darkness", "{B}").spell(
        vec![],
        // Rules 615.1a, 611.2c: covers sources that arrive later too.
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
