use crate::helpers::*;
use crate::ids::JOLT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jolt: You may tap or untap target artifact, creature, or land.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JOLT, "Jolt", "{2}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Creature,
            CardType::Land,
        ]))],
        Effect::seq(vec![
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
            draw_next_upkeep(),
        ]),
    )
}
