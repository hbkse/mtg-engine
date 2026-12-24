use crate::helpers::*;
use crate::ids::PUNISH_IGNORANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Punish Ignorance: Counter target spell. Its controller loses 3 life and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PUNISH_IGNORANCE, "Punish Ignorance", "{W}{U}{U}{B}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            lose(3, PlayerRef::ControllerOfTarget(0)),
            Effect::gain_life(3),
        ]),
    )
}
