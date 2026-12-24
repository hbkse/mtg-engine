use crate::helpers::*;
use crate::ids::MENTAL_MODULATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mental Modulation: This spell costs {1} less to cast during your turn.
// Tap target artifact or creature.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MENTAL_MODULATION, "Mental Modulation", "{1}{U}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(Condition::YourTurn),
        })
        .spell(
            vec![TargetSpec::object(artifact_or_creature())],
            Effect::seq(vec![Effect::Tap(Objects::Target(0)), Effect::draw(1)]),
        )
}
