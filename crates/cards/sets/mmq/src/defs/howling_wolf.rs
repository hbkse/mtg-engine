use crate::ids::HOWLING_WOLF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Howling Wolf: When this creature enters, you may search your library for up to three cards named Howling Wolf, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOWLING_WOLF,
        "Howling Wolf",
        "{2}{G}{G}",
        &["Wolf"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().named("Howling Wolf"),
                max: Amount::Fixed(3),
                together: vec![],
                destination: CardDestination::Hand,
            }),
        })
        .with_text("When this creature enters, you may search your library for up to three cards named Howling Wolf, reveal them, put them into your hand, then shuffle."),
    )
}
