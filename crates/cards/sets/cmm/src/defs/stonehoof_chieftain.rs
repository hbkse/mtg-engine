use crate::helpers::*;
use crate::ids::STONEHOOF_CHIEFTAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Stonehoof Chieftain: Trample, indestructible
// Whenever another creature you control attacks, it gains trample and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEHOOF_CHIEFTAIN,
        "Stonehoof Chieftain",
        "{7}{G}",
        &["Centaur", "Warrior"],
        8,
        8,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Indestructible])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().other()),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Triggering, Keyword::Trample),
                Effect::gain_keyword(Objects::Triggering, Keyword::Indestructible),
            ]),
        )
        .with_text(
            "Whenever another creature you control attacks, it gains trample and indestructible until end of turn.",
        ),
    )
}
