use crate::ids::RESCUER_CHWINGA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rescuer Chwinga: Flash
// Natural Shelter — When this creature enters, you may return another permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESCUER_CHWINGA,
        "Rescuer Chwinga",
        "{1}{W}",
        &["Elemental", "Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent().you_control().other(),
                    1,
                )
                .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ])),
        })
        .with_text("Natural Shelter — When this creature enters, you may return another permanent you control to its owner's hand."),
    )
}
