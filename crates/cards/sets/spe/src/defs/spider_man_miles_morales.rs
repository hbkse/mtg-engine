use crate::helpers::*;
use crate::ids::SPIDER_MAN_MILES_MORALES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Spider-Man, Miles Morales: Vigilance, trample (Attacking doesn't cause this creature to tap. He can deal excess combat damage to the player he's attacking.)
// Whenever Spider-Man enters or attacks, put a +1/+1 counter on each other creature you control. Those creatures gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_MAN_MILES_MORALES,
        "Spider-Man, Miles Morales",
        "{4}{G}{G}",
        &["Spider", "Human", "Hero"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::call("those", Objects::Matching(creatures_you_control().other())),
                plus_one_counter_on(Objects::named("those")),
                Effect::gain_keyword(Objects::named("those"), Keyword::Trample),
            ]),
        )
        .with_text("Whenever Spider-Man enters or attacks, put a +1/+1 counter on each other creature you control. Those creatures gain trample until end of turn."),
    )
}
