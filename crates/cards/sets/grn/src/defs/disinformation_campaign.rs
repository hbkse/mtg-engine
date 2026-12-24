use crate::ids::DISINFORMATION_CAMPAIGN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Disinformation Campaign: When this enchantment enters, you draw a card and each opponent discards a card.
// Whenever you surveil, return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        DISINFORMATION_CAMPAIGN,
        "Disinformation Campaign",
        "{1}{U}{B}",
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::Discard {
                    player: PlayerRef::ThatPlayer,
                    count: Some(Amount::Fixed(1)),
                }),
            },
        ]))
        .with_text(
            "When this enchantment enters, you draw a card and each opponent discards a card.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::surveils(Who::You),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Whenever you surveil, return this enchantment to its owner's hand."),
    )
}
