use crate::helpers::*;
use crate::ids::CYCLOPEAN_TOMB;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CharacteristicChanges, Condition, Effect, ForAsLongAs, Objects, PlayerRef,
};
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Cyclopean Tomb: {2}, {T}: Put a mire counter on target non-Swamp land. That land is a Swamp for as long as it has a mire counter on it. Activate only during your upkeep.
// When this artifact is put into a graveyard from the battlefield, at the beginning of each of your upkeeps for the rest of the game, remove all mire counters from a land that a mire counter was put onto with this artifact but that a mire counter has not been removed from with this artifact.
pub fn card() -> CardDefinition {
    let remembered = || ObjectFilter::in_zone(FilterZone::Any).remembered_by_source();
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::artifact(CYCLOPEAN_TOMB, "Cyclopean Tomb", "{4}")
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::All(vec![
                    Condition::YourTurn,
                    Condition::DuringStep(Step::Upkeep),
                ])),
                ..ActivatedAbility::new(
                    vec![mana("{2}"), Cost::Tap],
                    vec![TargetSpec::object(land().not_subtype("Swamp"))],
                    Effect::seq(vec![
                        put_counters(Objects::Target(0), named("mire"), 1),
                        // Rule 607.2: the lands it has put one on, for the
                        // ability below.
                        Effect::Remember(Objects::Matching(
                            ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                                remembered(),
                                land()
                                    .among(Objects::Target(0))
                                    .with_counter(named("mire")),
                            ]),
                        )),
                        // Rules 305.7, 611.2b: a Swamp and nothing else.
                        Effect::ForAsLongAs {
                            condition: ForAsLongAs::Matches {
                                what: Objects::Target(0),
                                filter: ObjectFilter::permanent().with_counter(named("mire")),
                            },
                            effect: Box::new(Effect::Continuous {
                                what: Objects::Target(0),
                                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                    set_subtypes: Some(strings(&["Swamp"])),
                                    ..Default::default()
                                }),
                                until_end_of_turn: false,
                            }),
                        },
                    ]),
                )
            })
            .with_text("{2}, {T}: Put a mire counter on target non-Swamp land. That land is a Swamp for as long as it has a mire counter on it. Activate only during your upkeep."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::delayed(
                    DelayedAt::WheneverForRestOfGame(Box::new(Trigger::your_upkeep())),
                    Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            land().remembered_by_source(),
                            1,
                        )
                        .named("cleared"),
                        remove_all_from_each(land().among(Objects::named("cleared")), "mire"),
                        Effect::Remember(Objects::Matching(
                            remembered().with(Predicate::Not(Box::new(Predicate::Is(Objects::named("cleared"))))),
                        )),
                    ]),
                ),
            )
            .with_text("When this artifact is put into a graveyard from the battlefield, at the beginning of each of your upkeeps for the rest of the game, remove all mire counters from a land that a mire counter was put onto with this artifact but that a mire counter has not been removed from with this artifact."),
        )
}
