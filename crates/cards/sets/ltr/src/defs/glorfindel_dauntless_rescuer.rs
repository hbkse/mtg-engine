use crate::ids::GLORFINDEL_DAUNTLESS_RESCUER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Glorfindel, Dauntless Rescuer: Whenever you scry, choose one and Glorfindel gets +1/+1 until end of turn.
// • Glorfindel must be blocked this turn if able.
// • Glorfindel can't be blocked by more than one creature each combat this turn.
pub fn card() -> CardDefinition {
    let mode = |rule| {
        (
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 1),
                Effect::restrict(Objects::This, rule),
            ]),
        )
    };
    CardDefinition::creature(
        GLORFINDEL_DAUNTLESS_RESCUER,
        "Glorfindel, Dauntless Rescuer",
        "{2}{G}",
        &["Elf", "Noble"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::scries(Who::You),
            None,
            vec![
                mode(Restriction::must_be_blocked_if_able()),
                mode(Restriction::MaxBlockers(1)),
            ],
            false,
        )
        .with_text("Whenever you scry, choose one and Glorfindel gets +1/+1 until end of turn.\n• Glorfindel must be blocked this turn if able.\n• Glorfindel can't be blocked by more than one creature each combat this turn."),
    )
}
