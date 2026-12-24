use crate::helpers::*;
use crate::ids::GRIXIS_CHARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grixis Charm: Choose one —
// • Return target permanent to its owner's hand.
// • Target creature gets -4/-4 until end of turn.
// • Creatures you control get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRIXIS_CHARM, "Grixis Charm", "{U}{B}{R}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (vec![TargetSpec::creature()], Effect::pump(0, -4, -4)),
        (vec![], pump_team(2, 0)),
    ])
}
