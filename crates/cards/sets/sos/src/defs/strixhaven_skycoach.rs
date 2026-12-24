use crate::ids::STRIXHAVEN_SKYCOACH;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Strixhaven Skycoach: Flying
// When this Vehicle enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STRIXHAVEN_SKYCOACH, "Strixhaven Skycoach", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::basic_land_card_in_library(),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                }),
            })
            .with_text("When this Vehicle enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(Ability::crew(2))
}
