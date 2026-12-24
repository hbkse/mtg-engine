use crate::helpers::*;
use crate::ids::DIVERT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Divert: Change the target of target spell with a single target unless that spell's controller pays {2}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIVERT, "Divert", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_single_target(),
        )],
        unless_paid(
            PlayerRef::ControllerOfTarget(0),
            mana_to_pay("{2}"),
            Effect::change_target(0),
        ),
    )
}
