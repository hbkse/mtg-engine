use crate::ids::OUTWIT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Outwit: Counter target spell that targets a player.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OUTWIT, "Outwit", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().targeting_player(ControllerFilter::Any),
        )],
        Effect::counter(0),
    )
}
