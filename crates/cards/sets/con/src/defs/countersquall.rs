use crate::helpers::*;
use crate::ids::COUNTERSQUALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Countersquall: Counter target noncreature spell. Its controller loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COUNTERSQUALL, "Countersquall", "{U}{B}").spell(
        vec![TargetSpec::object(noncreature_spell())],
        Effect::seq(vec![
            Effect::counter(0),
            lose(2, PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
