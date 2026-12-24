use crate::ids::SPELLSCORN_COVEN_TAKE_IT_BACK;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Spellscorn Coven: Flying
// When this creature enters, each opponent discards a card.
// // Take It Back: Return target spell to its owner's hand. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLSCORN_COVEN_TAKE_IT_BACK,
        "Spellscorn Coven",
        "{3}{B}",
        &["Faerie", "Warlock"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::Discard {
            player: PlayerRef::EachOpponent,
            count: Some(Amount::Fixed(1)),
        })
        .with_text("When this creature enters, each opponent discards a card."),
    )
    .with_adventure(
        CardDefinition::instant(SPELLSCORN_COVEN_TAKE_IT_BACK, "Take It Back", "{2}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::spell()],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
    )
}
