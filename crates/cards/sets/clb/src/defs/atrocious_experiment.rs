use crate::helpers::*;
use crate::ids::ATROCIOUS_EXPERIMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Atrocious Experiment: Target player mills two cards, draws two cards, and loses 2 life. (To mill a card, a player puts the top card of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ATROCIOUS_EXPERIMENT, "Atrocious Experiment", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            lose(2, PlayerRef::Target(0)),
        ]),
    )
}
