use crate::ids::WALL_OF_SHARDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wall of Shards: Defender, flying
// Cumulative upkeep—An opponent gains 1 life. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_SHARDS, "Wall of Shards", "{1}{W}", &["Wall"], 1, 8)
        .with_supertype(Supertype::Snow)
        .with_keywords(&[Keyword::Defender, Keyword::Flying])
        // Rule 118.1: an action as the cost (one opponent in a two-player
        // game).
        .with_ability(Ability::cumulative_upkeep_with(
            ResolutionCost::Perform {
                effect: Box::new(Effect::GainLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(1),
                }),
                payable: None,
            },
            "Cumulative upkeep—An opponent gains 1 life.",
        ))
}
