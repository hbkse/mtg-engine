use crate::ids::ABIGALE_POET_LAUREATE_HEROIC_STANZA;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Abigale, Poet Laureate: Flying
// Whenever you cast a creature spell, Abigale becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Heroic Stanza: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABIGALE_POET_LAUREATE_HEROIC_STANZA,
        "Abigale, Poet Laureate",
        "{1}{W}{B}",
        &["Bird", "Bard"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(Creature)),
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("Whenever you cast a creature spell, Abigale becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(
            ABIGALE_POET_LAUREATE_HEROIC_STANZA,
            "Heroic Stanza",
            "{1}{W/B}",
        )
        .spell(
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ),
    )
}
