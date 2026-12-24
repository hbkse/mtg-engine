use crate::ids::MIND_WARP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Mind Warp: Look at target player's hand and choose X cards from it. That player discards those cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_WARP, "Mind Warp", "{X}{3}{B}").spell(
        vec![TargetSpec::player()],
        // Rules 107.3, 608.2h: exactly X (all of them if fewer).
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand(),
            min: u32::MAX,
            max: u32::MAX,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![Together::AtMost(Amount::X)],
        },
    )
}
