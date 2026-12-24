use crate::ids::OBERTH_CLASS_STARSHIP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Oberth-Class Starship: When this Spacecraft enters, search your library for a basic Plains card, reveal it, put it into your hand, then shuffle.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
// 6+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OBERTH_CLASS_STARSHIP, "Oberth-Class Starship", "{1}{W}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(Land)
                        .supertype(Basic)
                        .subtype("Plains"),
                    1,
                    CardDestination::Hand,
                ),
            )
            .with_text("When this Spacecraft enters, search your library for a basic Plains card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(Ability::station())
        .station_symbol(6, vec![Ability::Keyword(Keyword::Flying)], true)
}
