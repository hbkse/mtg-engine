use crate::ids::GITAXIAN_PROBE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Gitaxian Probe: ({U/P} can be paid with either {U} or 2 life.)
// Look at target player's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GITAXIAN_PROBE, "Gitaxian Probe", "{U/P}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::LookAt {
                what: Objects::Matching(
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
                ),
                player: PlayerRef::Controller,
            },
            Effect::draw(1),
        ]),
    )
}
