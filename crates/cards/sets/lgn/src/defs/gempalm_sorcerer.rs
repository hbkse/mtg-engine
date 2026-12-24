use crate::helpers::*;
use crate::ids::GEMPALM_SORCERER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gempalm Sorcerer: Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
// When you cycle this card, Wizard creatures gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEMPALM_SORCERER,
        "Gempalm Sorcerer",
        "{2}{U}",
        &["Human", "Wizard", "Sorcerer"],
        2,
        2,
    )
    .with_ability(Ability::cycling("{2}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_of_type("Wizard")),
                Keyword::Flying,
            ),
        )
        .with_text("When you cycle this card, Wizard creatures gain flying until end of turn."),
    )
}
