use crate::helpers::*;
use crate::ids::BATTLE_CRY;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Battle Cry: Untap all white creatures you control.
// Whenever a creature blocks this turn, it gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BATTLE_CRY, "Battle Cry", "{2}{W}").spell(
        // Rule 603.7a: each time a creature blocks for the rest of the turn.
        vec![],
        Effect::seq(vec![
            Effect::Untap(Objects::Matching(
                creatures_you_control().color(Color::White),
            )),
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::Blocks {
                    what: ObjectFilter::creature(),
                    each_creature: false,
                    blocked: None,
                })),
                Effect::pump(Objects::Triggering, 0, 1),
            ),
        ]),
    )
}
