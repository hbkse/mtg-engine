use crate::helpers::*;
use crate::ids::SOUL_SHACKLED_ZOMBIE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul-Shackled Zombie: When this creature enters, exile up to two target cards from a single graveyard. If at least one creature card was exiled this way, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_SHACKLED_ZOMBIE,
        "Soul-Shackled Zombie",
        "{3}{B}",
        &["Zombie"],
        4,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![
            TargetSpec::object(ObjectFilter::card_in_graveyard()).optional(),
            TargetSpec::object(ObjectFilter::card_in_graveyard())
                .optional()
                .same_zone_as(0),
        ],
        {
            let exile_both = vec![
                Effect::exile(Objects::Target(0)),
                Effect::exile(Objects::Target(1)),
            ];
            let with_drain = Effect::seq([exile_both.clone(), vec![drain_that_much(2)]].concat());
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                        .with_type(Creature),
                },
                with_drain.clone(),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Target(1),
                        filter: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                            .with_type(Creature),
                    },
                    with_drain,
                    Effect::seq(exile_both),
                ),
            )
        },
    ).with_text("When this creature enters, exile up to two target cards from a single graveyard. If at least one creature card was exiled this way, each opponent loses 2 life and you gain 2 life."))
}
