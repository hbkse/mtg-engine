use crate::helpers::*;
use crate::ids::TOPAZ_DRAGON_ENTROPIC_CLOUD;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Topaz Dragon: Flying, deathtouch
// // Entropic Cloud: Creatures you control gain deathtouch until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOPAZ_DRAGON_ENTROPIC_CLOUD,
        "Topaz Dragon",
        "{4}{B}{B}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
    .with_adventure(
        CardDefinition::instant(TOPAZ_DRAGON_ENTROPIC_CLOUD, "Entropic Cloud", "{1}{B}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Deathtouch,
                ),
            ),
    )
}
