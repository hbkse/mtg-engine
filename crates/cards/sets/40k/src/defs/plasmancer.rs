use crate::ids::PLASMANCER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Plasmancer: Flying
// Dynastic Advisor — When this creature enters, search your library for a basic Swamp card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLASMANCER,
        "Plasmancer",
        "{2}{B}{B}",
        &["Necron", "Wizard"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library().subtype("Swamp"),
                1,
                CardDestination::Hand,
            ),
        )
        .with_text("Dynastic Advisor — When this creature enters, search your library for a basic Swamp card, reveal it, put it into your hand, then shuffle."),
    )
}
