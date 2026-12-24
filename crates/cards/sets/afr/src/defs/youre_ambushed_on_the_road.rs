use crate::helpers::*;
use crate::ids::YOURE_AMBUSHED_ON_THE_ROAD;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// You're Ambushed on the Road: Choose one —
// • Make a Retreat — Return target creature you control to its owner's hand.
// • Stand and Fight — Target creature gets +1/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        YOURE_AMBUSHED_ON_THE_ROAD,
        "You're Ambushed on the Road",
        "{W}",
    )
    .modal(vec![
        (
            vec![TargetSpec::object(creatures_you_control())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (vec![TargetSpec::creature()], Effect::pump(0, 1, 3)),
    ])
}
