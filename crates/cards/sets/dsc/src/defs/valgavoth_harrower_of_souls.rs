use crate::helpers::*;
use crate::ids::VALGAVOTH_HARROWER_OF_SOULS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};

// Valgavoth, Harrower of Souls: Flying
// Ward—Pay 2 life.
// Whenever an opponent loses life for the first time during each of their turns, put a +1/+1 counter on Valgavoth and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALGAVOTH_HARROWER_OF_SOULS,
        "Valgavoth, Harrower of Souls",
        "{2}{B}{R}",
        &["Elder", "Demon"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("", 2))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::life_lost(Who::Opponent)
                    .with(EventPredicate::PlayerIs(PlayerRef::ActivePlayer))
                    .nth(1),
            ),
            vec![],
            Effect::seq(vec![plus_one_counter(Objects::This), Effect::draw(1)]),
        )
        .with_text("Whenever an opponent loses life for the first time during each of their turns, put a +1/+1 counter on Valgavoth and draw a card."),
    )
}
