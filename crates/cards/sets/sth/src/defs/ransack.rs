use crate::ids::RANSACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ransack: Look at the top five cards of target player's library. Put any number of them on the bottom of that library in any order and the rest on top of the library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RANSACK, "Ransack", "{3}{U}").spell(
        vec![TargetSpec::player()],
        Effect::Fateseal {
            amount: Amount::Fixed(5),
            library: PlayerRef::Target(0),
        },
    )
}
