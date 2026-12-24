use crate::ids::ENERVATE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Enervate: Tap target artifact, creature, or land.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENERVATE, "Enervate", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Creature,
            CardType::Land,
        ]))],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::Delayed {
                at: DelayedAt::NextUpkeep,
                effect: Box::new(Effect::draw(1)),
                targets: vec![],
                this_turn: false,
            },
        ]),
    )
}
