use crate::ids::CHORUS_OF_THE_TIDES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chorus of the Tides: Flying
// Heroic — Whenever you cast a spell that targets this creature, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHORUS_OF_THE_TIDES,
        "Chorus of the Tides",
        "{3}{U}",
        &["Siren"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::scry(1),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, scry 1."),
    )
}
