use crate::helpers::*;
use crate::ids::ROILING_WATERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Roiling Waters: Return up to two target creatures your opponents control to their owners' hands. Target player draws two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROILING_WATERS, "Roiling Waters", "{5}{U}{U}").spell(
        // Rule 601.2c: the "up to two" takes places 0 and 1, the player 2.
        vec![
            TargetSpec::object(opponents_creature()).up_to(Amount::Fixed(2)),
            TargetSpec::player(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::ReturnToHand(Objects::Target(1)),
            Effect::DrawCards {
                player: PlayerRef::Target(2),
                count: Amount::Fixed(2),
            },
        ]),
    )
}
