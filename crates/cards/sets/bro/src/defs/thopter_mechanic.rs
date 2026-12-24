use crate::helpers::*;
use crate::ids::THOPTER_MECHANIC;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Thopter Mechanic: Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
// When this creature dies, create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THOPTER_MECHANIC, "Thopter Mechanic", "{1}{U}", &["Human", "Artificer"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, Some(2)),
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("Whenever you draw your second card each turn, put a +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::create_tokens(token("bro", token_ids::THOPTER_1_1_COLORLESS), 1),
            )
            .with_text("When this creature dies, create a 1/1 colorless Thopter artifact creature token with flying."),
        )
}
