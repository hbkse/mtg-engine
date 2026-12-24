use crate::ids::BRINEBORN_CUTTHROAT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Brineborn Cutthroat: Flash. Whenever you cast a spell during an opponent's turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRINEBORN_CUTTHROAT,
        "Brineborn Cutthroat",
        "{1}{U}",
        &["Merfolk", "Pirate"],
        2,
        1,
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::triggered_if(
        Trigger::you_cast(ObjectFilter::spell()),
        Condition::Not(Box::new(Condition::YourTurn)),
        vec![],
        Effect::plus_one_counters_on_self(1),
    ).with_text("Whenever you cast a spell during an opponent's turn, put a +1/+1 counter on this creature."))
}
