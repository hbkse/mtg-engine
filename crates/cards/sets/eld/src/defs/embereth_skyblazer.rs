use crate::helpers::*;
use crate::ids::EMBERETH_SKYBLAZER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Embereth Skyblazer: During your turn, this creature has flying.
// Whenever this creature attacks, you may pay {2}{R}. If you do, creatures you control get +X/+0 until end of turn, where X is the number of opponents you have.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBERETH_SKYBLAZER,
        "Embereth Skyblazer",
        "{3}{R}",
        &["Human", "Knight"],
        4,
        3,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::CountPlayers {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(Condition::All(vec![])),
                    },
                    toughness: Amount::Fixed(0),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {2}{R}. If you do, creatures you control get +X/+0 until end of turn, where X is the number of opponents you have."),
    )
}
