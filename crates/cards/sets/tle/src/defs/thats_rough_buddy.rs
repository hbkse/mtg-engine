use crate::helpers::*;
use crate::ids::THATS_ROUGH_BUDDY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// That's Rough Buddy: Put a +1/+1 counter on target creature. Put two +1/+1 counters on that creature instead if a creature left the battlefield under your control this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THATS_ROUGH_BUDDY, "That's Rough Buddy", "{1}{W}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::if_else(
                    Condition::happened_this_turn(EventFilter::leaves_battlefield(
                        creatures_you_control(),
                    )),
                    plus_one(Objects::Target(0), 2),
                    plus_one(Objects::Target(0), 1),
                ),
                Effect::draw(1),
            ]),
        )
}
