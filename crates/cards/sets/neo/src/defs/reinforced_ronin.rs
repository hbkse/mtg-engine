use crate::helpers::*;
use crate::ids::REINFORCED_RONIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Reinforced Ronin: Haste
// At the beginning of your end step, return this creature to its owner's hand.
// Channel — {1}{R}, Discard this card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REINFORCED_RONIN,
        "Reinforced Ronin",
        "{R}",
        &["Human", "Samurai"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("At the beginning of your end step, return this creature to its owner's hand."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::DiscardThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("Channel — {1}{R}, Discard this card: Draw a card."),
    )
}
