use crate::helpers::*;
use crate::ids::ENSLAVED_HORROR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};

// Enslaved Horror: When this creature enters, each other player may return a creature card from their graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENSLAVED_HORROR, "Enslaved Horror", "{3}{B}", &["Horror"], 4, 4)
        .with_ability(
            Ability::when_enters(Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChooseCards {
                    chooser: PlayerRef::ThatPlayer,
                    from: CardSource::Graveyard,
                    filter: creature_card_in_your_graveyard(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }),
            })
            .with_text("When this creature enters, each other player may return a creature card from their graveyard to the battlefield."),
        )
}
