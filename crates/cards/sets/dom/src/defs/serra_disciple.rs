use crate::helpers::*;
use crate::ids::SERRA_DISCIPLE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Serra Disciple: Flying, first strike
// Whenever you cast a historic spell, this creature gets +1/+1 until end of turn. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERRA_DISCIPLE,
        "Serra Disciple",
        "{1}{W}",
        &["Bird", "Cleric"],
        1,
        1,
    )
    .with_keywords(&[Flying, FirstStrike])
    .with_ability(
        Ability::triggered(historic_spell_cast(), vec![], Effect::pump_self(1, 1)).with_text(
            "Whenever you cast a historic spell, this creature gets +1/+1 until end of turn.",
        ),
    )
}
