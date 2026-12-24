use crate::helpers::*;
use crate::ids::VALERIA_RICHARDS_PRECOCIOUS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Valeria Richards, Precocious: Noncreature spells you cast cost {1} less to cast.
// Whenever you cast your first noncreature spell each turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALERIA_RICHARDS_PRECOCIOUS,
        "Valeria Richards, Precocious",
        "{3}{U}",
        &["Human", "Scientist", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: noncreature_spell(),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, noncreature_spell(), 1),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast your first noncreature spell each turn, draw a card."),
    )
}
