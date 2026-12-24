use crate::helpers::{discard_for, lose};
use crate::ids::DEMOGORGONS_CLUTCHES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Demogorgon's Clutches: Target opponent discards two cards, mills two cards, and loses 2 life. (To mill a card, a player puts the top card of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEMOGORGONS_CLUTCHES, "Demogorgon's Clutches", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            discard_for(2, PlayerRef::Target(0)),
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            lose(2, PlayerRef::Target(0)),
        ]),
    )
}
