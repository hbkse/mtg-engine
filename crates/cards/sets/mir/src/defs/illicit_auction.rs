use crate::ids::ILLICIT_AUCTION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Illicit Auction: Each player may bid life for control of target creature. You start the bidding with a bid of 0. In turn order, each player may top the high bid. The bidding ends if the high bid stands. The high bidder loses life equal to the high bid and gains control of the creature. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ILLICIT_AUCTION, "Illicit Auction", "{3}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::BidLife {
            players: vec![PlayerRef::EachPlayerStartingWithYou],
            opening: Amount::Fixed(0),
            // Rule 611.2a: indefinitely.
            then: Box::new(Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::ThatPlayer,
                until_end_of_turn: false,
            }),
        },
    )
}
