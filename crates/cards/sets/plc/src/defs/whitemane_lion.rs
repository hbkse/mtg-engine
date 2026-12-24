use crate::helpers::*;
use crate::ids::WHITEMANE_LION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Whitemane Lion: Flash
// When this creature enters, return a creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHITEMANE_LION, "Whitemane Lion", "{1}{W}", &["Cat"], 2, 2)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            // Not a target; it may return itself.
            Ability::when_enters(Effect::seq(vec![
                Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                    .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]))
            .with_text(
                "When this creature enters, return a creature you control to its owner's hand.",
            ),
        )
}
