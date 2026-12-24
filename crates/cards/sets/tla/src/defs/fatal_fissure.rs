use crate::helpers::*;
use crate::ids::FATAL_FISSURE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Fatal Fissure: Choose target creature. When that creature dies this turn, you earthbend 4. (Target land you control becomes a 0/0 creature with haste that's still a land. Put four +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATAL_FISSURE, "Fatal Fissure", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        // Rule 603.7b: a delayed trigger with a stated duration; its own
        // target, the land, is chosen as it's put on the stack (603.3d).
        Effect::Delayed {
            at: DelayedAt::LeavesBattlefield {
                target: Objects::Target(0),
                to_graveyard: true,
                to_exile: false,
                elsewhere: false,
            },
            effect: Box::new(Effect::earthbend(0, 4)),
            targets: vec![land_you_control()],
            this_turn: true,
        },
    )
}
