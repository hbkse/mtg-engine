use crate::ids::VOICE_OF_ALL;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Voice of All: Flying
// As this creature enters, choose a color.
// This creature has protection from the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOICE_OF_ALL, "Voice of All", "{2}{W}{W}", &["Angel"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        // Rule 702.16a: protection from the color chosen as it entered.
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
        ))
}
