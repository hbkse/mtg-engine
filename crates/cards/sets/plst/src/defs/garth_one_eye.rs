use crate::ids::{
    BLACK_LOTUS, BRAINGEYSER, DISENCHANT, GARTH_ONE_EYE, REGROWTH, SHIVAN_DRAGON, TERROR,
};
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Garth One-Eye: {T}: Choose a card name that hasn't been chosen from among Disenchant, Braingeyser, Terror, Shivan Dragon, Regrowth, and Black Lotus. Create a copy of the card with the chosen name. You may cast the copy. (You still pay its costs.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARTH_ONE_EYE,
        "Garth One-Eye",
        "{W}{U}{B}{R}{G}",
        &["Human", "Wizard"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            // Rule 707.13.
            Effect::CastCopyOfCardNotYetChosen {
                among: vec![
                    DISENCHANT,
                    BRAINGEYSER,
                    TERROR,
                    SHIVAN_DRAGON,
                    REGROWTH,
                    BLACK_LOTUS,
                ],
            },
        )
        .with_text("{T}: Choose a card name that hasn't been chosen from among Disenchant, Braingeyser, Terror, Shivan Dragon, Regrowth, and Black Lotus. Create a copy of the card with the chosen name. You may cast the copy. (You still pay its costs.)"),
    )
}
