use crate::ids::PAINS_REWARD;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Pain's Reward: Each player may bid life. You start the bidding with a bid of any number. In turn order, each player may top the high bid. The bidding ends if the high bid stands. The high bidder loses life equal to the high bid and draws four cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PAINS_REWARD, "Pain's Reward", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseNumber { min: 0, max: None },
            Effect::BidLife {
                players: vec![PlayerRef::EachPlayerStartingWithYou],
                opening: Amount::ChosenNumber,
                then: Box::new(Effect::DrawCards {
                    player: PlayerRef::ThatPlayer,
                    count: Amount::Fixed(4),
                }),
            },
        ]),
    )
}
