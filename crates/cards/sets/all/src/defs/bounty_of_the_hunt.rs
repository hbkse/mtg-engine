use crate::helpers::ice_age::pitch;
use crate::helpers::*;
use crate::ids::BOUNTY_OF_THE_HUNT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Bounty of the Hunt: You may exile a green card from your hand rather than pay this spell's mana cost.
// Distribute three +1/+1 counters among one, two, or three target creatures. For each +1/+1 counter you put on a creature this way, remove a +1/+1 counter from that creature at the beginning of the next cleanup step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOUNTY_OF_THE_HUNT, "Bounty of the Hunt", "{3}{G}{G}")
        .with_ability(pitch(Color::Green, 0))
        .spell(
            // Rule 608.2c: "this way": the counters actually put on each.
            vec![TargetSpec::creature().divided_among_at_most(3, 3)],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                }
                .named("hunting"),
                Effect::delayed(
                    DelayedAt::NextCleanup,
                    Effect::RemoveCounters {
                        from: Objects::named("hunting"),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Listings,
                    },
                ),
            ]),
        )
}
