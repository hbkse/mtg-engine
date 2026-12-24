use crate::helpers::*;
use crate::ids::MALBORO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Malboro: Bad Breath — When this creature enters, each opponent discards a card, loses 2 life, and exiles the top three cards of their library.
// Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MALBORO, "Malboro", "{4}{B}{B}", &["Plant", "Horror"], 4, 4)
        .with_ability(
            Ability::when_enters(Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::seq(vec![
                    discard_for(1, PlayerRef::ThatPlayer),
                    lose(2, PlayerRef::ThatPlayer),
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::ThatPlayer,
                        count: Box::new(Amount::Fixed(3)),
                    }),
                ])),
            })
            .with_text("Bad Breath — When this creature enters, each opponent discards a card, loses 2 life, and exiles the top three cards of their library."),
        )
        .with_ability(Ability::typecycling("Swamp", "{2}"))
}
