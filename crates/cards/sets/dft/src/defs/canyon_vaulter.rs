use crate::helpers::*;
use crate::ids::CANYON_VAULTER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Canyon Vaulter: Whenever this creature saddles a Mount or crews a Vehicle during your main phase, that Mount or Vehicle gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANYON_VAULTER,
        "Canyon Vaulter",
        "{1}{W}",
        &["Kor", "Pilot"],
        3,
        1,
    )
    .with_ability(
        crews_or_saddles_during_your_main_phase(Effect::gain_keyword(
            Objects::TriggeringOther,
            Keyword::Flying,
        ))
        .with_text("Whenever this creature saddles a Mount or crews a Vehicle during your main phase, that Mount or Vehicle gains flying until end of turn."),
    )
}
