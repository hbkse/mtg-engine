use crate::helpers::*;
use crate::ids::RECKLESS_VELOCITAUR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Reckless Velocitaur: Whenever this creature saddles a Mount or crews a Vehicle during your main phase, that Mount or Vehicle gets +2/+0 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_VELOCITAUR,
        "Reckless Velocitaur",
        "{3}{R}",
        &["Minotaur", "Pilot"],
        3,
        3,
    )
    .with_ability(
        crews_or_saddles_during_your_main_phase(Effect::seq(vec![
            Effect::pump(Objects::TriggeringOther, 2, 0),
            Effect::gain_keyword(Objects::TriggeringOther, Keyword::Trample),
        ]))
        .with_text("Whenever this creature saddles a Mount or crews a Vehicle during your main phase, that Mount or Vehicle gets +2/+0 and gains trample until end of turn."),
    )
}
