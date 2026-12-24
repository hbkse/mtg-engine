use crate::helpers::*;
use crate::ids::SHRIEKING_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Shrieking Drake: Flying
// When this creature enters, return a creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHRIEKING_DRAKE, "Shrieking Drake", "{U}", &["Drake"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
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
