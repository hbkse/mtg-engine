use crate::helpers::*;
use crate::ids::UNDERMINE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Undermine: Counter target spell. Its controller loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNDERMINE, "Undermine", "{U}{U}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::seq(vec![
            Effect::counter(0),
            lose(3, PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
