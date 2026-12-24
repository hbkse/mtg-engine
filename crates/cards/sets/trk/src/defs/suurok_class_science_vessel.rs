use crate::ids::SUUROK_CLASS_SCIENCE_VESSEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Suurok-Class Science Vessel: When this Spacecraft enters, draw a card.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 5+.)
// 5+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        SUUROK_CLASS_SCIENCE_VESSEL,
        "Suurok-Class Science Vessel",
        "{2}{U}",
    )
    .with_subtypes(&["Spacecraft"])
    .with_pt(3, 2)
    .with_ability(
        Ability::when_enters(Effect::draw(1))
            .with_text("When this Spacecraft enters, draw a card."),
    )
    .with_ability(Ability::station())
    .station_symbol(5, vec![Ability::Keyword(Keyword::Flying)], true)
}
