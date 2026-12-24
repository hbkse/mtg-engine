use crate::ids::SQUADRON_HAWK;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Squadron Hawk: Flying
// When this creature enters, you may search your library for up to three cards named Squadron Hawk, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUADRON_HAWK,
        "Squadron Hawk",
        "{1}{W}",
        &["Bird"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().named("Squadron Hawk"),
                max: Amount::Fixed(3),
                together: vec![],
                destination: CardDestination::Hand,
            }),
        })
        .with_text("When this creature enters, you may search your library for up to three cards named Squadron Hawk, reveal them, put them into your hand, then shuffle."),
    )
}
