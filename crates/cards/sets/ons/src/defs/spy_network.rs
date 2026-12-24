use crate::helpers::*;
use crate::ids::SPY_NETWORK;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spy Network: Look at target player's hand, the top card of that player's library, and any face-down creatures they control. Look at the top four cards of your library, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPY_NETWORK, "Spy Network", "{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
            Effect::LookAt {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(1)),
                },
                player: PlayerRef::Controller,
            },
            Effect::LookAt {
                what: Objects::Matching(
                    ObjectFilter::creature()
                        .face_down(true)
                        .controlled_by_target(0),
                ),
                player: PlayerRef::Controller,
            },
            rearrange_top(Amount::Fixed(4)),
        ]),
    )
}
