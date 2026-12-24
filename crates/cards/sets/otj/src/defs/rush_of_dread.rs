use crate::helpers::*;
use crate::ids::RUSH_OF_DREAD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rush of Dread: Spree (Choose one or more additional costs.)
// + {1} — Target opponent sacrifices half the creatures they control of their choice, rounded up.
// + {2} — Target opponent discards half the cards in their hand, rounded up.
// + {2} — Target opponent loses half their life, rounded up.
pub fn card() -> CardDefinition {
    // Rule 107.1a: rounded up.
    let half = |of: Amount| Amount::Half {
        of: Box::new(of),
        round_up: true,
    };
    CardDefinition::sorcery(RUSH_OF_DREAD, "Rush of Dread", "{1}{B}{B}").spree(vec![
        (
            "{1}",
            vec![TargetSpec::opponent()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: half(count(ObjectFilter::creature().controlled_by_target(0))),
            },
        ),
        (
            "{2}",
            vec![TargetSpec::opponent()],
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(half(count(
                    ObjectFilter::card_in_hand().controlled_by_target(0),
                ))),
            },
        ),
        (
            "{2}",
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: half(Amount::LifeOf(PlayerRef::Target(0))),
            },
        ),
    ])
}
