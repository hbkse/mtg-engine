use crate::helpers::*;
use crate::ids::BLOODSKY_BERSERKER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Bloodsky Berserker: Whenever you cast your second spell each turn, put two +1/+1 counters on this creature. It gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODSKY_BERSERKER,
        "Bloodsky Berserker",
        "{1}{B}",
        &["Human", "Berserker"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
                Effect::gain_keyword(Objects::This, Menace),
            ]),
        )
        .with_text("Whenever you cast your second spell each turn, put two +1/+1 counters on this creature. It gains menace until end of turn."),
    )
}
