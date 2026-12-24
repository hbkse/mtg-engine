use crate::helpers::*;
use crate::ids::FRENZIED_DEVILS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Frenzied Devils: Haste
// Whenever you cast a noncreature spell, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRENZIED_DEVILS,
        "Frenzied Devils",
        "{4}{R}",
        &["Devil"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text(
            "Whenever you cast a noncreature spell, this creature gets +2/+2 until end of turn.",
        ),
    )
}
