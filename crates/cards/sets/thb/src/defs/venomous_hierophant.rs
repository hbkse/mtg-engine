use crate::ids::VENOMOUS_HIEROPHANT;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Venomous Hierophant: Deathtouch
// When this creature enters, mill three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENOMOUS_HIEROPHANT,
        "Venomous Hierophant",
        "{3}{B}",
        &["Gorgon", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(3),
        })
        .with_text("When this creature enters, mill three cards."),
    )
}
