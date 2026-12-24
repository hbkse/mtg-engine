use crate::ids::PLUNGE_INTO_WINTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Plunge into Winter: Tap up to one target creature. Scry 1, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PLUNGE_INTO_WINTER, "Plunge into Winter", "{1}{W}").spell(
        vec![TargetSpec::creature().optional()],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::scry(1),
            Effect::draw(1),
        ]),
    )
}
