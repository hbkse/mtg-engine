use crate::helpers::*;
use crate::ids::TRADE_SECRETS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trade Secrets: Target opponent draws two cards, then you draw up to four cards. That opponent may repeat this process as many times as they choose.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRADE_SECRETS, "Trade Secrets", "{1}{U}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::Process(Box::new(Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            // Your choice also when the opponent has it all done again.
            Effect::ChosenBy {
                chooser: PlayerRef::Controller,
                effect: Box::new(Effect::ChoiceOf((0..=4).map(Effect::draw).collect())),
            },
            Effect::ChosenBy {
                chooser: PlayerRef::Target(0),
                effect: Box::new(may(Effect::RepeatProcess)),
            },
        ]))),
    )
}
