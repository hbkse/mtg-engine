use crate::ids::INVASIVE_SPECIES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Invasive Species: When this creature enters, return another permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INVASIVE_SPECIES,
        "Invasive Species",
        "{2}{G}",
        &["Insect"],
        3,
        3,
    )
    .with_ability(
        // Not targeted: the permanent is chosen as the ability resolves.
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::permanent().you_control().other(),
                1,
            )
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text(
            "When this creature enters, return another permanent you control to its owner's hand.",
        ),
    )
}
