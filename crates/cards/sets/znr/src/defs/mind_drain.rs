use crate::helpers::*;
use crate::ids::MIND_DRAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mind Drain: Target opponent discards two cards, mills a card, and loses 1 life. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_DRAIN, "Mind Drain", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            discard_for(2, PlayerRef::Target(0)),
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
            lose(1, PlayerRef::Target(0)),
            Effect::gain_life(1),
        ]),
    )
}
