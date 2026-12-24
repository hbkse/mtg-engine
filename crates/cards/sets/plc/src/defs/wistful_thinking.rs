use crate::helpers::*;
use crate::ids::WISTFUL_THINKING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Wistful Thinking: Target player draws two cards, then discards four cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WISTFUL_THINKING, "Wistful Thinking", "{2}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            discard_for(4, PlayerRef::Target(0)),
        ]),
    )
}
