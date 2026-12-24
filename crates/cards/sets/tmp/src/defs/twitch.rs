use crate::ids::TWITCH;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Twitch: You may tap or untap target artifact, creature, or land.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TWITCH, "Twitch", "{2}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[Artifact, Creature, Land]),
        )],
        Effect::seq(vec![
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
            Effect::draw(1),
        ]),
    )
}
