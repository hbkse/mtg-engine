use crate::ids::AVIARY_MECHANIC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Aviary Mechanic: When this creature enters, you may return another permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVIARY_MECHANIC,
        "Aviary Mechanic",
        "{1}{W}",
        &["Dwarf", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent().you_control().other(),
                    1,
                ).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ])),
        })
        .with_text("When this creature enters, you may return another permanent you control to its owner's hand."),
    )
}
