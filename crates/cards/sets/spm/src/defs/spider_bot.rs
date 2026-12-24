use crate::ids::SPIDER_BOT;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Spider-Bot: Reach
// When this creature enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIDER_BOT, "Spider-Bot", "{2}", &["Spider", "Robot", "Scout"], 2, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Reach])
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(ObjectFilter::basic_land_card_in_library(), 1, CardDestination::TopOfLibrary)),
            })
            .with_text("When this creature enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top."),
        )
}
