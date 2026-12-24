use crate::ids::COMPASS_GNOME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Compass Gnome: When this creature enters, you may search your library for a basic land card or Cave card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COMPASS_GNOME, "Compass Gnome", "{2}", &["Gnome"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().any_of(vec![
                        ObjectFilter::basic_land_card_in_library(),
                        ObjectFilter::card_in_library().subtype("Cave"),
                    ]),
                    1,
                    CardDestination::TopOfLibrary,
                )),
            })
            .with_text("When this creature enters, you may search your library for a basic land card or Cave card, reveal it, then shuffle and put that card on top."),
        )
}
