use crate::helpers::*;
use crate::ids::SPOROLOTH_ANCIENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Sporoloth Ancient: At the beginning of your upkeep, put a spore counter on this creature.
// Creatures you control have "Remove two spore counters from this creature: Create a 1/1 green Saproling creature token."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPOROLOTH_ANCIENT,
        "Sporoloth Ancient",
        "{3}{G}{G}",
        &["Fungus"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            put_counters(Objects::This, named("spore"), 1),
        )
        .with_text("At the beginning of your upkeep, put a spore counter on this creature."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: named("spore"),
                    count: 2,
                }],
                vec![],
                Effect::create_tokens(token("fut", token_ids::SAPROLING), 1),
            )
            .with_text("Remove two spore counters from this creature: Create a 1/1 green Saproling creature token."),
        ),
    }))
}
