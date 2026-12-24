use crate::ids::NOGGLE_BRIDGEBREAKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Noggle Bridgebreaker: When this creature enters, return a land you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOGGLE_BRIDGEBREAKER,
        "Noggle Bridgebreaker",
        "{2}{U/R}{U/R}",
        &["Noggle", "Rogue"],
        4,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                1,
            )
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text("When this creature enters, return a land you control to its owner's hand."),
    )
}
