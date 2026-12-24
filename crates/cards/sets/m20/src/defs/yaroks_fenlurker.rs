use crate::helpers::*;
use crate::ids::YAROKS_FENLURKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Yarok's Fenlurker: When this creature enters, each opponent exiles a card from their hand.
// {2}{B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAROKS_FENLURKER,
        "Yarok's Fenlurker",
        "{B}{B}",
        &["Horror"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::ChooseCards {
                chooser: PlayerRef::ThatPlayer,
                from: CardSource::HandOf(PlayerRef::ThatPlayer),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            }),
        })
        .with_text("When this creature enters, each opponent exiles a card from their hand."),
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{2}{B}: This creature gets +1/+1 until end of turn."),
    )
}
