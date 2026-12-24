use crate::helpers::*;
use crate::ids::FLEETFOOT_PANTHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;

// Fleetfoot Panther: Flash
// When this creature enters, return a green or white creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEETFOOT_PANTHER,
        "Fleetfoot Panther",
        "{1}{G}{W}",
        &["Cat"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // Not targeted: chosen as it resolves (rule 608.2d).
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: creatures_you_control()
                    .color(Color::Green)
                    .color(Color::White),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }.named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text("When this creature enters, return a green or white creature you control to its owner's hand."),
    )
}
