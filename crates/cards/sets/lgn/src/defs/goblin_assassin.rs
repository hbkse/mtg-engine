use crate::ids::GOBLIN_ASSASSIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Goblin Assassin: Whenever this creature or another Goblin enters, each player flips a coin. Each player whose coin comes up tails sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_ASSASSIN,
        "Goblin Assassin",
        "{3}{R}{R}",
        &["Goblin", "Assassin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Goblin"),
            ])),
            vec![],
            Effect::seq(vec![
                Effect::EachFlipsCoin {
                    players: vec![PlayerRef::EachPlayer],
                },
                Effect::PlayerSacrifices {
                    player: PlayerRef::CoinCameUpTails,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("Whenever this creature or another Goblin enters, each player flips a coin. Each player whose coin comes up tails sacrifices a creature of their choice."),
    )
}
