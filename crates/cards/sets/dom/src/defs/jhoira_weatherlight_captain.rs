use crate::helpers::*;
use crate::ids::JHOIRA_WEATHERLIGHT_CAPTAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jhoira, Weatherlight Captain: Whenever you cast a historic spell, draw a card. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JHOIRA_WEATHERLIGHT_CAPTAIN,
        "Jhoira, Weatherlight Captain",
        "{2}{U}{R}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(historic_spell_cast(), vec![], Effect::draw(1))
            .with_text("Whenever you cast a historic spell, draw a card."),
    )
}
