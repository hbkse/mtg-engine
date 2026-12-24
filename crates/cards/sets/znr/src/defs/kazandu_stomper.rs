use crate::ids::KAZANDU_STOMPER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kazandu Stomper: Trample
// When this creature enters, return up to two lands you control to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAZANDU_STOMPER,
        "Kazandu Stomper",
        "{5}{G}",
        &["Beast"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                count: Amount::Fixed(2),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text(
            "When this creature enters, return up to two lands you control to their owner's hand.",
        ),
    )
}
