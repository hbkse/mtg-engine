use crate::helpers::*;
use crate::ids::EMBALMED_ASCENDANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Embalmed Ascendant: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// When this creature enters, create a 2/2 black Zombie creature token.
// Max speed — Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBALMED_ASCENDANT,
        "Embalmed Ascendant",
        "{1}{W}{B}",
        &["Zombie"],
        1,
        2,
    )
    .with_ability(Ability::start_your_engines())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("dft", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text("When this creature enters, create a 2/2 black Zombie creature token."),
    )
    .with_ability(Ability::max_speed(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_control()),
            vec![],
            drain(1),
        )
        .with_text("Max speed — Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life."),
    ))
}
