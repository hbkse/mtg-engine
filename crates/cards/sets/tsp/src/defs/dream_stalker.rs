use crate::ids::DREAM_STALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dream Stalker: When this creature enters, return a permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAM_STALKER,
        "Dream Stalker",
        "{1}{U}",
        &["Illusion"],
        1,
        5,
    )
    .with_ability(
        // Not a target; it may return itself.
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
