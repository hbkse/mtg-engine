use crate::ids::BELLOWING_BRUISER_BEAT_A_PATH;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bellowing Bruiser: Haste
// // Beat a Path: Up to two target creatures can't block this turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLOWING_BRUISER_BEAT_A_PATH,
        "Bellowing Bruiser",
        "{4}{R}",
        &["Ogre"],
        4,
        4,
    )
    .with_keywords(&[Haste])
    .with_adventure(
        CardDefinition::sorcery(BELLOWING_BRUISER_BEAT_A_PATH, "Beat a Path", "{2}{R}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![
                    TargetSpec::creature().optional(),
                    TargetSpec::creature().optional(),
                ],
                Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
            ),
    )
}
