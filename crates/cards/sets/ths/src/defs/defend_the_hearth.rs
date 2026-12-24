use crate::ids::DEFEND_THE_HEARTH;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Defend the Hearth: Prevent all combat damage that would be dealt to players this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFEND_THE_HEARTH, "Defend the Hearth", "{1}{G}").spell(
        vec![],
        // Rules 615.1a, 611.2c: a prevention effect for the rest of the turn.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: Some(Who::Any),
            from: None,
            amount: Default::default(),
            then: None,
        })]),
    )
}
