use crate::helpers::*;
use crate::ids::WANDERWINE_DISTRACTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wanderwine Distracter: Whenever this creature becomes tapped, target creature an opponent controls gets -3/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERWINE_DISTRACTER,
        "Wanderwine Distracter",
        "{3}{U}",
        &["Merfolk", "Wizard"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![TargetSpec::object(opponents_creature())],
            Effect::pump(0, -3, 0),
        )
        .with_text("Whenever this creature becomes tapped, target creature an opponent controls gets -3/-0 until end of turn."),
    )
}
