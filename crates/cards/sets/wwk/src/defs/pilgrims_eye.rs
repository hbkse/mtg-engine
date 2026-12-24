use crate::helpers::*;
use crate::ids::PILGRIMS_EYE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};

// Pilgrim's Eye: Flying
// When this creature enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PILGRIMS_EYE, "Pilgrim's Eye", "{3}", &["Thopter"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(search_basic_lands(1, CardDestination::Hand)),
            })
            .with_text("When this creature enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
}
