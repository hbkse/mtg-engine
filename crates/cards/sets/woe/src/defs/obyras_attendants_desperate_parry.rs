use crate::ids::OBYRAS_ATTENDANTS_DESPERATE_PARRY;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Obyra's Attendants: Flying
// // Desperate Parry: Target creature gets -4/-0 until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBYRAS_ATTENDANTS_DESPERATE_PARRY,
        "Obyra's Attendants",
        "{4}{U}",
        &["Faerie", "Wizard"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    .with_adventure(
        CardDefinition::instant(
            OBYRAS_ATTENDANTS_DESPERATE_PARRY,
            "Desperate Parry",
            "{1}{U}",
        )
        .with_subtypes(&["Adventure"])
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -4, 0)),
    )
}
