use crate::ids::NOGGLE_RANSACKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Noggle Ransacker: When this creature enters, each player draws two cards, then discards a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOGGLE_RANSACKER,
        "Noggle Ransacker",
        "{2}{U/R}",
        &["Noggle", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(2),
            },
            Effect::DiscardAtRandom {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(1),
            },
        ]))
        .with_text("When this creature enters, each player draws two cards, then discards a card at random."),
    )
}
