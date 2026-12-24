use crate::helpers::*;
use crate::ids::JOLENE_PLUNDERING_PUGILIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jolene, Plundering Pugilist: Whenever you attack with one or more creatures with power 4 or greater, create a Treasure token.
// {1}{R}, Sacrifice a Treasure: Jolene deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOLENE_PLUNDERING_PUGILIST,
        "Jolene, Plundering Pugilist",
        "{1}{R}{G}",
        &["Human", "Mercenary"],
        4,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Attacked)
                    .by(Who::You)
                    .with(EventPredicate::ObjectsAtLeast {
                        filter: ObjectFilter::creature().min_power(4),
                        n: 1,
                    }),
            ),
            vec![],
            Effect::create_tokens(token("otj", token_ids::TREASURE), 1),
        )
        .with_text("Whenever you attack with one or more creatures with power 4 or greater, create a Treasure token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Treasure")),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{1}{R}, Sacrifice a Treasure: Jolene deals 1 damage to any target."),
    )
}
