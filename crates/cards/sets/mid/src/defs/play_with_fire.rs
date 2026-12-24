use crate::ids::PLAY_WITH_FIRE;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Play with Fire: Play with Fire deals 2 damage to any target. If a player is dealt damage this way, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PLAY_WITH_FIRE, "Play with Fire", "{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(2, 0),
            // Rule 120.3: only if a player was actually dealt damage (not
            // prevented) by this spell.
            Effect::when(
                Condition::Happened {
                    event: EventFilter::player_dealt_damage(Who::Any, None)
                        .source(ObjectFilter::attached_self()),
                    window: Window::ThisResolution,
                },
                Effect::scry(1),
            ),
        ]),
    )
}
