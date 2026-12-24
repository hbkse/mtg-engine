use crate::helpers::*;
use crate::ids::SUNSCORCH_REGENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sunscorch Regent: Flying
// Whenever an opponent casts a spell, put a +1/+1 counter on this creature and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSCORCH_REGENT,
        "Sunscorch Regent",
        "{3}{W}{W}",
        &["Dragon"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::This),
                Effect::gain_life(1),
            ]),
        )
        .with_text("Whenever an opponent casts a spell, put a +1/+1 counter on this creature and you gain 1 life."),
    )
}
