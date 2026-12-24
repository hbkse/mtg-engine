use crate::helpers::*;
use crate::ids::GERMINATION_PRACTICUM;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Germination Practicum: Put two +1/+1 counters on each creature you control.
// Paradigm (Then exile this spell. After you first resolve a spell with this name, you may cast a copy of it from exile without paying its mana cost at the beginning of each of your first main phases.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GERMINATION_PRACTICUM, "Germination Practicum", "{3}{G}{G}")
        .with_subtypes(&["Lesson"])
        .with_keywords(&[Paradigm])
        .spell(
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(creatures_you_control()),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        )
}
