use crate::helpers::*;
use crate::ids::WHISPERS_OF_EMRAKUL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Whispers of Emrakul: Target opponent discards a card at random.
// Delirium — If there are four or more card types among cards in your graveyard, that player discards two cards at random instead.
pub fn card() -> CardDefinition {
    let discard = |n: i32| Effect::DiscardAtRandom {
        player: PlayerRef::Target(0),
        count: Amount::Fixed(n),
    };
    CardDefinition::sorcery(WHISPERS_OF_EMRAKUL, "Whispers of Emrakul", "{1}{B}").spell(
        vec![TargetSpec::opponent()],
        // Rule 614.15: the spell's own "instead".
        Effect::if_else(delirium(), discard(2), discard(1)),
    )
}
