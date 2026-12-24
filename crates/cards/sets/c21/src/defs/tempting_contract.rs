use crate::helpers::*;
use crate::ids::TEMPTING_CONTRACT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tempting Contract: At the beginning of your upkeep, each opponent may create a Treasure token. For each opponent who does, you create a Treasure token.
pub fn card() -> CardDefinition {
    let treasure = |player| {
        Effect::create_tokens_for(player, token("stx", token_ids::TREASURE), Amount::Fixed(1))
    };
    CardDefinition::artifact(TEMPTING_CONTRACT, "Tempting Contract", "{4}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        treasure(PlayerRef::ThatPlayer),
                        treasure(PlayerRef::Controller),
                    ])),
                }),
            },
        )
        .with_text("At the beginning of your upkeep, each opponent may create a Treasure token. For each opponent who does, you create a Treasure token."),
    )
}
