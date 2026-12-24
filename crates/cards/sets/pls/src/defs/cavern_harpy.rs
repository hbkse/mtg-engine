use crate::helpers::*;
use crate::ids::CAVERN_HARPY;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;

// Cavern Harpy: Flying
// When this creature enters, return a blue or black creature you control to its owner's hand.
// Pay 1 life: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAVERN_HARPY,
        "Cavern Harpy",
        "{U}{B}",
        &["Harpy", "Beast"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // Not targeted: chosen as it resolves (rule 608.2d).
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: creatures_you_control()
                    .color(Color::Blue)
                    .color(Color::Black),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }.named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text("When this creature enters, return a blue or black creature you control to its owner's hand."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(1)],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Pay 1 life: Return this creature to its owner's hand."),
    )
}
