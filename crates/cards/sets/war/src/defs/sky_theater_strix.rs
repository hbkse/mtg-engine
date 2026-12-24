use crate::helpers::*;
use crate::ids::SKY_THEATER_STRIX;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sky Theater Strix: Flying
// Whenever you cast a noncreature spell, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKY_THEATER_STRIX,
        "Sky Theater Strix",
        "{1}{U}",
        &["Bird"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text(
            "Whenever you cast a noncreature spell, this creature gets +1/+0 until end of turn.",
        ),
    )
}
