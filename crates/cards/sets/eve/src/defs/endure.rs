use crate::ids::ENDURE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Endure: Prevent all damage that would be dealt to you and permanents you control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENDURE, "Endure", "{3}{W}{W}").spell(
        vec![],
        // Rule 615.1a: a prevention effect for the rest of the turn.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::permanent().you_control()),
            to_player: Some(Who::You),
            from: None,
            amount: Default::default(),
            then: None,
        })]),
    )
}
