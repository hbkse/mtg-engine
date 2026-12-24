use crate::ids::LORE_BROKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Lore Broker: {T}: Each player draws a card, then discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORE_BROKER,
        "Lore Broker",
        "{1}{U}",
        &["Human", "Rogue"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            // Everyone draws, then everyone discards (rule 101.4).
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(1),
                    }),
                },
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::Discard {
                        player: PlayerRef::ThatPlayer,
                        count: Some(Amount::Fixed(1)),
                    }),
                },
            ]),
        )
        .with_text("{T}: Each player draws a card, then discards a card."),
    )
}
