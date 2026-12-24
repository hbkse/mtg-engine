use crate::ids::MYSTERIOUS_EGG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mysterious Egg: Whenever this creature mutates, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYSTERIOUS_EGG, "Mysterious Egg", "{1}", &["Egg"], 0, 2).with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever this creature mutates, put a +1/+1 counter on it."),
    )
}
