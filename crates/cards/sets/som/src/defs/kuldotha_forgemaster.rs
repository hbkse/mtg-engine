use crate::ids::KULDOTHA_FORGEMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kuldotha Forgemaster: {T}, Sacrifice three artifacts: Search your library for an artifact card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KULDOTHA_FORGEMASTER,
        "Kuldotha Forgemaster",
        "{5}",
        &["Construct"],
        3,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::sacrifice_permanents(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    3,
                    vec![],
                ),
            ],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Artifact),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{T}, Sacrifice three artifacts: Search your library for an artifact card, put it onto the battlefield, then shuffle."),
    )
}
