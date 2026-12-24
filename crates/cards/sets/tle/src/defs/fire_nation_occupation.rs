use crate::helpers::*;
use crate::ids::FIRE_NATION_OCCUPATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Fire Nation Occupation: When this enchantment enters, create a 2/2 red Soldier creature token with firebending 1. (Whenever it attacks, add {R}. This mana lasts until end of combat.)
// Whenever you cast a spell during an opponent's turn, create a 2/2 red Soldier creature token with firebending 1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIRE_NATION_OCCUPATION, "Fire Nation Occupation", "{2}{B}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("tla", token_ids::SOLDIER_2_2_RED_FIREBENDING_1),
                1,
            ))
            .with_text("When this enchantment enters, create a 2/2 red Soldier creature token with firebending 1."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::casts(Who::You, ObjectFilter::spell())),
                    condition: Condition::Not(Box::new(Condition::YourTurn)),
                },
                vec![],
                Effect::create_tokens(token("tla", token_ids::SOLDIER_2_2_RED_FIREBENDING_1), 1),
            )
            .with_text("Whenever you cast a spell during an opponent's turn, create a 2/2 red Soldier creature token with firebending 1."),
        )
}
