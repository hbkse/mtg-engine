use crate::helpers::*;
use crate::ids::FEED_THE_SERPENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Feed the Serpent: Exile target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEED_THE_SERPENT, "Feed the Serpent", "{2}{B}{B}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::exile(Objects::Target(0)),
    )
}
