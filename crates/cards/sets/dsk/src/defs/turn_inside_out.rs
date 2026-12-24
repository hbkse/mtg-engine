use crate::ids::TURN_INSIDE_OUT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Turn Inside Out: Target creature gets +3/+0 until end of turn. When it dies this turn, manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TURN_INSIDE_OUT, "Turn Inside Out", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 0),
            // Rule 603.7b: a delayed trigger that lasts this turn; it
            // checks that the creature died (not that it was exiled).
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::when(
                    mtg_engine_core::effect::Condition::happened_this_turn(EventFilter::dies(
                        ObjectFilter::creature().with(Predicate::IsTarget(0)),
                    )),
                    Effect::manifest_dread(),
                ),
            )
            .this_turn(),
        ]),
    )
}
