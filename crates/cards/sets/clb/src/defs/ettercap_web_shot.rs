use crate::helpers::*;
use crate::ids::ETTERCAP_WEB_SHOT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ettercap: Reach
// // Web Shot: Destroy target creature with flying. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETTERCAP_WEB_SHOT,
        "Ettercap",
        "{4}{G}",
        &["Spider", "Beast"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Reach])
    .with_adventure(
        CardDefinition::instant(ETTERCAP_WEB_SHOT, "Web Shot", "{2}{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(
                    ObjectFilter::creature().with_keyword(Keyword::Flying),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
    )
}
