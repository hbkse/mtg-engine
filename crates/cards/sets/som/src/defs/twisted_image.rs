use crate::ids::TWISTED_IMAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Twisted Image: Switch target creature's power and toughness until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TWISTED_IMAGE, "Twisted Image", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::SwitchPowerToughness,
            ),
            Effect::draw(1),
        ]),
    )
}
