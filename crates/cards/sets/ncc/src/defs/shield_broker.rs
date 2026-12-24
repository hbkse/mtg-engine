use crate::helpers::*;
use crate::ids::SHIELD_BROKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Shield Broker: When this creature enters, put a shield counter on target noncommander creature you don't control. You gain control of that creature for as long as it has a shield counter on it. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIELD_BROKER,
        "Shield Broker",
        "{3}{U}{U}",
        &["Octopus", "Advisor"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                opponents_creature().with(!Predicate::Commander),
            )],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::shield(), 1),
                // Rule 611.2b: without the counter, the duration never starts.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().with_counter(CounterKind::shield()),
                    },
                    effect: Box::new(Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        // `ForAsLongAs` replaces the "until end of turn" duration.
                        until_end_of_turn: true,
                    }),
                },
            ]),
        )
        .with_text("When this creature enters, put a shield counter on target noncommander creature you don't control. You gain control of that creature for as long as it has a shield counter on it."),
    )
}
