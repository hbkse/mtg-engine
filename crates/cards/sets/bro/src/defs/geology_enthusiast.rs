use crate::helpers::*;
use crate::ids::GEOLOGY_ENTHUSIAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Geology Enthusiast: At the beginning of your end step, create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// {6}: Draw a card and put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEOLOGY_ENTHUSIAST,
        "Geology Enthusiast",
        "{3}{U}{U}",
        &["Human", "Artificer"],
        2,
        5,
    )
    .with_ability(
        Ability::triggered(Trigger::your_end_step(), vec![], create_powerstones(1))
            .with_text("At the beginning of your end step, create a tapped Powerstone token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{6}")],
            vec![],
            Effect::seq(vec![Effect::draw(1), plus_one_counter_on(Objects::This)]),
        )
        .with_text("{6}: Draw a card and put a +1/+1 counter on this creature."),
    )
}
