use crate::helpers::*;
use crate::ids::FATHOM_FEEDER;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Fathom Feeder: Devoid (This card has no color.)
// Deathtouch
// Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card of their library.)
// {3}{U}{B}: Draw a card. Each opponent exiles the top card of their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FATHOM_FEEDER,
        "Fathom Feeder",
        "{U}{B}",
        &["Eldrazi", "Drone"],
        1,
        1,
    )
    .devoid()
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::ingest())
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}{B}")],
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::ThatPlayer,
                        count: Box::new(Amount::Fixed(1)),
                    })),
                },
            ]),
        )
        .with_text("{3}{U}{B}: Draw a card. Each opponent exiles the top card of their library."),
    )
}
