use crate::ids::YOUNG_WOLF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Young Wolf: Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(YOUNG_WOLF, "Young Wolf", "{G}", &["Wolf"], 1, 1)
        .with_ability(Ability::undying())
}
