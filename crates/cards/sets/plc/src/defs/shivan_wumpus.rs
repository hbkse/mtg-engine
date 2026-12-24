use crate::ids::SHIVAN_WUMPUS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Shivan Wumpus: Trample
// When this creature enters, any player may sacrifice a land of their choice. If a player does, put this creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIVAN_WUMPUS, "Shivan Wumpus", "{3}{R}", &["Beast"], 6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            // Starting with the active player (rule 101.4), each player in
            // turn may sacrifice a land; it goes on top of its owner's library
            // only while it's still on the battlefield.
            Ability::when_enters(Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ThatPlayer,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .controlled_by_that_player(),
                    },
                    then: Some(Box::new(Effect::PutIntoLibrary {
                        what: Objects::This,
                        position: LibraryPosition::Top,
                    })),
                    otherwise: None,
                }),
            })
            .with_text("When this creature enters, any player may sacrifice a land of their choice. If a player does, put this creature on top of its owner's library."),
        )
}
