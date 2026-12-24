use crate::helpers::*;
use crate::ids::BRIGONE_SOLDIER_OF_MELETIS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Brigone, Soldier of Meletis: Vigilance
// Heroic — Whenever you cast a spell that targets Brigone, put a +1/+1 counter on Brigone.
// {T}, Remove a +1/+1 counter from Brigone: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIGONE_SOLDIER_OF_MELETIS,
        "Brigone, Soldier of Meletis",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Heroic — Whenever you cast a spell that targets Brigone, put a +1/+1 counter on Brigone."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: 1,
                },
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{T}, Remove a +1/+1 counter from Brigone: Draw a card."),
    )
}
