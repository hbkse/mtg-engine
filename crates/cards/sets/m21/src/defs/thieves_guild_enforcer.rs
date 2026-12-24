use crate::helpers::*;
use crate::ids::THIEVES_GUILD_ENFORCER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Thieves' Guild Enforcer: Flash
// Whenever this creature or another Rogue you control enters, each opponent mills two cards.
// As long as an opponent has eight or more cards in their graveyard, this creature gets +2/+1 and has deathtouch.
pub fn card() -> CardDefinition {
    // Rule 404.1: each player's own graveyard.
    let an_opponent_has_eight = || Condition::AmountAtLeast {
        amount: Amount::CountPlayers {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                ),
                n: 8,
            }),
        },
        n: 1,
    };
    CardDefinition::creature(
        THIEVES_GUILD_ENFORCER,
        "Thieves' Guild Enforcer",
        "{B}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::enters(
                    ObjectFilter::permanent()
                        .you_control()
                        .subtype("Rogue")
                        .other(),
                ),
            ]),
            vec![],
            Effect::Mill {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(2),
            },
        )
        .with_text("Whenever this creature or another Rogue you control enters, each opponent mills two cards."),
    )
    .with_ability(Ability::as_long_as(
        an_opponent_has_eight(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(Ability::as_long_as(
        an_opponent_has_eight(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Deathtouch)),
        },
    ))
}
