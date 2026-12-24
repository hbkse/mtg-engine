use crate::helpers::*;
use crate::ids::PEER_INTO_THE_ABYSS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Peer into the Abyss: Target player draws cards equal to half the number of cards in their library and loses half their life. Round up each time.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PEER_INTO_THE_ABYSS, "Peer into the Abyss", "{4}{B}{B}{B}").spell(
        vec![TargetSpec::player()],
        // Rule 107.1a: rounded up, as the card says.
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Half {
                    of: Box::new(count(
                        ObjectFilter::card_in_library().controlled_by_target(0),
                    )),
                    round_up: true,
                },
            },
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Half {
                    of: Box::new(Amount::LifeOf(PlayerRef::Target(0))),
                    round_up: true,
                },
            },
        ]),
    )
}
