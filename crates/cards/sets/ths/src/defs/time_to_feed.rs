use crate::helpers::*;
use crate::ids::TIME_TO_FEED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Time to Feed: Choose target creature an opponent controls. When that creature dies this turn, you gain 3 life. Target creature you control fights that creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TIME_TO_FEED, "Time to Feed", "{2}{G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().opponent_controls()),
            TargetSpec::object(creatures_you_control()),
        ],
        Effect::seq(vec![
            // Rule 603.7b: a delayed trigger that lasts this turn.
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::gain_life(3),
            )
            .this_turn(),
            Effect::Fight {
                a: Objects::Target(1),
                b: Objects::Target(0),
            },
        ]),
    )
}
