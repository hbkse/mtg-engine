use crate::ids::KOR_SKYFISHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kor Skyfisher: Flying
// When this creature enters, return a permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_SKYFISHER,
        "Kor Skyfisher",
        "{1}{W}",
        &["Kor", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::permanent().you_control(),
                1,
            )
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text(
            "When this creature enters, return a permanent you control to its owner's hand.",
        ),
    )
}
