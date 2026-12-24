use crate::helpers::*;
use crate::ids::PSYCHIC_BARRIER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Psychic Barrier: Counter target creature spell. Its controller loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PSYCHIC_BARRIER, "Psychic Barrier", "{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Creature),
        )],
        Effect::seq(vec![
            Effect::counter(0),
            lose(1, PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
