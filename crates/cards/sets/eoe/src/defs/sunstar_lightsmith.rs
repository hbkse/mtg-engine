use crate::helpers::*;
use crate::ids::SUNSTAR_LIGHTSMITH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sunstar Lightsmith: Whenever you cast your second spell each turn, put a +1/+1 counter on this creature and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSTAR_LIGHTSMITH,
        "Sunstar Lightsmith",
        "{3}{W}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::seq(vec![plus_one_counter(Objects::This), Effect::draw(1)]),
        )
        .with_text("Whenever you cast your second spell each turn, put a +1/+1 counter on this creature and draw a card."),
    )
}
