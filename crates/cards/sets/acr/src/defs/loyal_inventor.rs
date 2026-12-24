use crate::helpers::*;
use crate::ids::LOYAL_INVENTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Loyal Inventor: Vigilance
// When this creature enters, you may search your library for an artifact card, reveal it, then shuffle. Put that card into your hand if you control an Assassin. Otherwise, put that card on top of your library.
pub fn card() -> CardDefinition {
    // Nothing happens between the search and the check (608.2c), so where the
    // card goes is known as the search begins.
    let search = |destination| {
        Effect::search_library(
            ObjectFilter::card_in_library().with_type(CardType::Artifact),
            1,
            destination,
        )
    };
    CardDefinition::creature(
        LOYAL_INVENTOR,
        "Loyal Inventor",
        "{2}{U}",
        &["Human", "Artificer"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::if_else(
                control_at_least(
                    ObjectFilter::permanent().subtype("Assassin").you_control(),
                    1,
                ),
                search(CardDestination::Hand),
                search(CardDestination::TopOfLibrary),
            )),
        })
        .with_text("When this creature enters, you may search your library for an artifact card, reveal it, then shuffle. Put that card into your hand if you control an Assassin. Otherwise, put that card on top of your library."),
    )
}
