use crate::ids::GO_BLANK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Go Blank: Target player discards two cards. Then exile that player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GO_BLANK, "Go Blank", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Fixed(2)),
            },
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
            )),
        ]),
    )
}
