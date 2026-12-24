use crate::ids::A_GOOD_DAY_TO_DIE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// A Good Day to Die: Target creature gets +2/+0 until end of turn. When that creature dies this turn, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(A_GOOD_DAY_TO_DIE, "A Good Day to Die", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 0),
            // Rule 603.7b: a delayed trigger that lasts this turn.
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::draw(1),
            )
            .this_turn(),
        ]),
    )
}
