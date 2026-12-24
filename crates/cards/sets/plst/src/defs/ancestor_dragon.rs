use crate::ids::ANCESTOR_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ancestor Dragon: Flying. Whenever one or more creatures you control attack, you gain 1 life for each attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANCESTOR_DRAGON,
        "Ancestor Dragon",
        "{4}{W}{W}",
        &["Dragon"],
        5,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered(
        Trigger::attack(Who::You, 1),
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature().attacking()),
                what: Aggregate::Count,
            },
        },
    ).with_text("Whenever one or more creatures you control attack, you gain 1 life for each attacking creature."))
}
