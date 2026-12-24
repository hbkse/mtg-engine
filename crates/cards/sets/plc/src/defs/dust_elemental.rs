use crate::helpers::*;
use crate::ids::DUST_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Dust Elemental: Flash (You may cast this spell any time you could cast an instant.)
// Flying; fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// When this creature enters, return three creatures you control to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUST_ELEMENTAL,
        "Dust Elemental",
        "{2}{W}{W}",
        &["Elemental"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying, Keyword::Fear])
    .with_ability(
        // Not targets; fewer than three: return all of them (itself included).
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 3)
                .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text(
            "When this creature enters, return three creatures you control to their owner's hand.",
        ),
    )
}
