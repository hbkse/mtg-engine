use crate::helpers::*;
use crate::ids::SAFE_PASSAGE;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Safe Passage: Prevent all damage that would be dealt to you and creatures you control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAFE_PASSAGE, "Safe Passage", "{2}{W}").spell(
        vec![],
        // Rule 615.1a: a prevention effect for the rest of the turn, judged
        // as the damage would be dealt (creatures you control then).
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(creatures_you_control()),
            to_player: Some(Who::You),
            from: None,
            amount: Default::default(),
            then: None,
        })]),
    )
}
