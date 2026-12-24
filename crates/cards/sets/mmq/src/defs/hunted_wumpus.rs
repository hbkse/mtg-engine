use crate::ids::HUNTED_WUMPUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Hunted Wumpus: When this creature enters, each other player may put a creature card from their hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNTED_WUMPUS, "Hunted Wumpus", "{3}{G}", &["Beast"], 6, 6)
        .with_ability(
            Ability::when_enters(Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChooseCards {
                    chooser: PlayerRef::ThatPlayer,
                    from: CardSource::HandOf(PlayerRef::ThatPlayer),
                    filter: ObjectFilter::card_in_hand().with_type(Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }),
            })
            .with_text("When this creature enters, each other player may put a creature card from their hand onto the battlefield."),
        )
}
