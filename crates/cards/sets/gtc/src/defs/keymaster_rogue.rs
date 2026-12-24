use crate::helpers::*;
use crate::ids::KEYMASTER_ROGUE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Keymaster Rogue: This creature can't be blocked.
// When this creature enters, return a creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEYMASTER_ROGUE,
        "Keymaster Rogue",
        "{3}{U}",
        &["Human", "Rogue"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: creatures_you_control(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text("When this creature enters, return a creature you control to its owner's hand."),
    )
}
