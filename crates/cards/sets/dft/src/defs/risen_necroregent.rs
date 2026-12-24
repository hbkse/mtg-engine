use crate::helpers::*;
use crate::ids::RISEN_NECROREGENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Risen Necroregent: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Max speed — At the beginning of your end step, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RISEN_NECROREGENT,
        "Risen Necroregent",
        "{4}{B}",
        &["Zombie", "Cat", "Knight"],
        5,
        4,
    )
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::max_speed(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::create_tokens(token("dft", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text("Max speed — At the beginning of your end step, create a 2/2 black Zombie creature token."),
    ))
}
