use crate::ids::MAGES_CONTEST;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mages' Contest: You and target spell's controller bid life. You start the bidding with a bid of 1. In turn order, each player may top the high bid. The bidding ends if the high bid stands. The high bidder loses life equal to the high bid. If you win the bidding, counter that spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAGES_CONTEST, "Mages' Contest", "{1}{R}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        // Rule 101.4: you open the bidding; if you control the target spell,
        // nobody else bids.
        Effect::BidLife {
            players: vec![PlayerRef::Controller, PlayerRef::ControllerOfTarget(0)],
            opening: Amount::Fixed(1),
            then: Box::new(Effect::when(
                Condition::SamePlayer(PlayerRef::ThatPlayer, PlayerRef::Controller),
                Effect::counter(0),
            )),
        },
    )
}
