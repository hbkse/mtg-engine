use crate::ids::SILT_CRAWLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Silt Crawler: When this creature enters, tap all lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILT_CRAWLER, "Silt Crawler", "{2}{G}", &["Beast"], 3, 3).with_ability(
        Ability::when_enters(Effect::Tap(Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )))
        .with_text("When this creature enters, tap all lands you control."),
    )
}
