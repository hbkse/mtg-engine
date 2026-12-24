use crate::helpers::*;
use crate::ids::YOU_HEAR_SOMETHING_ON_WATCH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// You Hear Something on Watch: Choose one —
// • Rouse the Party — Creatures you control get +1/+1 until end of turn.
// • Set Off Traps — This spell deals 5 damage to target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        YOU_HEAR_SOMETHING_ON_WATCH,
        "You Hear Something on Watch",
        "{1}{W}",
    )
    .modal(vec![
        (vec![], pump_team(1, 1)),
        (
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::damage(5, 0),
        ),
    ])
}
