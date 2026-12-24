use crate::ids::DESPERATE_MEASURES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Desperate Measures: Target creature gets +1/-1 until end of turn. When it dies under your control this turn, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DESPERATE_MEASURES, "Desperate Measures", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, -1),
            // Rule 603.7b: a delayed trigger that lasts this turn; "under
            // your control" is the creature as it last existed (603.10a).
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::when(
                    Condition::happened_this_turn(EventFilter::dies(
                        ObjectFilter::creature()
                            .you_control()
                            .with(Predicate::IsTarget(0)),
                    )),
                    Effect::draw(2),
                ),
            )
            .this_turn(),
        ]),
    )
}
