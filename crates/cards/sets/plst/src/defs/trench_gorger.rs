use crate::helpers::*;
use crate::ids::TRENCH_GORGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Trench Gorger: Trample
// When this creature enters, you may search your library for any number of land cards, exile them, then shuffle. If you do, this creature has base power and base toughness each equal to the number of cards exiled this way.
pub fn card() -> CardDefinition {
    let exiled = || Amount::named("exiled");
    CardDefinition::creature(TRENCH_GORGER, "Trench Gorger", "{6}{U}{U}", &["Leviathan"], 6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::when_enters(may(Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                    u32::MAX,
                    CardDestination::Exile,
                )
                .named("exiled"),
                Effect::set_base_power_toughness(Objects::This, exiled(), exiled(), false),
            ])))
            .with_text("When this creature enters, you may search your library for any number of land cards, exile them, then shuffle. If you do, this creature has base power and base toughness each equal to the number of cards exiled this way."),
        )
}
