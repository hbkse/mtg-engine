use crate::ids::TOTEM_GUIDE_HARTEBEEST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Totem-Guide Hartebeest: When this creature enters, you may search your library for an Aura card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOTEM_GUIDE_HARTEBEEST,
        "Totem-Guide Hartebeest",
        "{4}{W}",
        &["Antelope"],
        2,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            // Rule 701.23a: a search, then a shuffle.
            effect: Box::new(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().subtype("Aura"),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            }),
        })
        .with_text("When this creature enters, you may search your library for an Aura card, reveal it, put it into your hand, then shuffle."),
    )
}
