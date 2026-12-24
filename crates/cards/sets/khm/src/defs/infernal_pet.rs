use crate::helpers::*;
use crate::ids::INFERNAL_PET;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Infernal Pet: Whenever you cast your second spell each turn, put a +1/+1 counter on this creature and it gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INFERNAL_PET, "Infernal Pet", "{2}{B}", &["Imp"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
                Effect::gain_keyword(Objects::This, Flying),
            ]),
        )
        .with_text("Whenever you cast your second spell each turn, put a +1/+1 counter on this creature and it gains flying until end of turn."),
    )
}
