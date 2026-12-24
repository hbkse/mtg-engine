use crate::helpers::*;
use crate::ids::BOFUR_RELIABLE_GUARDIAN_CONCERTED_CARE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bofur, Reliable Guardian: Lifelink
// // Concerted Care: Target artifact or creature you control gains hexproof and indestructible until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOFUR_RELIABLE_GUARDIAN_CONCERTED_CARE,
        "Bofur, Reliable Guardian",
        "{W}",
        &["Dwarf", "Scout"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_adventure(
        CardDefinition::instant(
            BOFUR_RELIABLE_GUARDIAN_CONCERTED_CARE,
            "Concerted Care",
            "{1}{W}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::object(artifact_or_creature().you_control())],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Hexproof),
                Effect::gain_keyword(Objects::Target(0), Indestructible),
            ]),
        ),
    )
}
