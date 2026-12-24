use crate::ids::THE_WRETCHED;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// The Wretched: At end of combat, gain control of all creatures blocking this creature for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_WRETCHED,
        "The Wretched",
        "{3}{B}{B}",
        &["Demon"],
        2,
        5,
    )
    .with_ability(
        Ability::triggered(
            // Rule 511.2: "at end of combat" triggers as the end of combat
            // step begins, while blocks still stand.
            Trigger::step_begins(Step::EndOfCombat, Who::Any),
            vec![],
            // Rule 611.2b: the control lasts while you control this.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::YouControlSource,
                effect: Box::new(Effect::GainControl {
                    // Rule 509.1g: in combat with this and not attacking, so
                    // blocking it.
                    what: Objects::Matching(
                        ObjectFilter::creature()
                            .in_combat_with_source()
                            .with(Predicate::Not(Box::new(Predicate::Attacking))),
                    ),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("At end of combat, gain control of all creatures blocking this creature for as long as you control this creature."),
    )
}
