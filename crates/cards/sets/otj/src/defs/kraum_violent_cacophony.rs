use crate::helpers::*;
use crate::ids::KRAUM_VIOLENT_CACOPHONY;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kraum, Violent Cacophony: Flying
// Whenever you cast your second spell each turn, put a +1/+1 counter on Kraum and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAUM_VIOLENT_CACOPHONY,
        "Kraum, Violent Cacophony",
        "{2}{U}{R}",
        &["Zombie", "Horror"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::draw(1),
            ]),
        )
        .with_text("Whenever you cast your second spell each turn, put a +1/+1 counter on Kraum and draw a card."),
    )
}
