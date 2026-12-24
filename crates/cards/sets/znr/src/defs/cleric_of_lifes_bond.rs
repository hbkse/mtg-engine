use crate::ids::CLERIC_OF_LIFES_BOND;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Cleric of Life's Bond: Whenever another Cleric you control enters, you gain 1 life.
// Whenever you gain life for the first time each turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLERIC_OF_LIFES_BOND,
        "Cleric of Life's Bond",
        "{W}{B}",
        &["Vampire", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().subtype("Cleric").other()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever another Cleric you control enters, you gain 1 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, true),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you gain life for the first time each turn, put a +1/+1 counter on this creature."),
    )
}
