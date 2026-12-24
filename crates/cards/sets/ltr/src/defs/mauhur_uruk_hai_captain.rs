use crate::ids::MAUHUR_URUK_HAI_CAPTAIN;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Mauhúr, Uruk-hai Captain: Menace
// If one or more +1/+1 counters would be put on an Army, Goblin, or Orc you control, that many plus one +1/+1 counters are put on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAUHUR_URUK_HAI_CAPTAIN,
        "Mauhúr, Uruk-hai Captain",
        "{B}{R}",
        &["Orc", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(
            ObjectFilter::permanent()
                .you_control()
                .subtype("Army")
                .subtype("Goblin")
                .subtype("Orc"),
            Some(CounterKind::PlusOnePlusOne),
            Who::Any,
        ),
        instead: Instead::plus(1),
    }))
}
