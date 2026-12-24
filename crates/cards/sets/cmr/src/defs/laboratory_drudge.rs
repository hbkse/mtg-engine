use crate::ids::LABORATORY_DRUDGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Laboratory Drudge: At the beginning of each end step, draw a card if you've cast a spell from a graveyard or activated an ability of a card in a graveyard this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LABORATORY_DRUDGE,
        "Laboratory Drudge",
        "{3}{U}",
        &["Zombie", "Horror"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            // Not an intervening "if" (603.4): checked as it resolves.
            Effect::when(
                Condition::Any(vec![
                    Condition::happened_this_turn(
                        EventFilter::cast(Who::You, ObjectFilter::spell())
                            .from(FilterZone::Graveyard),
                    ),
                    Condition::happened_this_turn(
                        EventFilter::new(EventKind::AbilityActivated)
                            .by(Who::You)
                            .from(FilterZone::Graveyard)
                            .with(EventPredicate::IncludingManaAbilities),
                    ),
                ]),
                Effect::draw(1),
            ),
        )
        .with_text("At the beginning of each end step, draw a card if you've cast a spell from a graveyard or activated an ability of a card in a graveyard this turn."),
    )
}
