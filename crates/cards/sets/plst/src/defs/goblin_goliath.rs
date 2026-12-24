use crate::helpers::*;
use crate::ids::GOBLIN_GOLIATH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Goblin Goliath: When this creature enters, create a number of 1/1 red Goblin creature tokens equal to the number of opponents you have.
// {3}{R}, {T}: If a source you control would deal damage to an opponent this turn, it deals double that damage to that player instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_GOLIATH,
        "Goblin Goliath",
        "{4}{R}{R}",
        &["Goblin", "Mutant"],
        5,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("gn2", token_ids::GOBLIN_1_1_RED),
            Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::All(vec![])),
            },
        ))
        .with_text("When this creature enters, create a number of 1/1 red Goblin creature tokens equal to the number of opponents you have."),
    )
    // Rules 614.1a / 611.2a: a replacement the player has this turn.
    .with_ability(
        Ability::activated(
            vec![mana("{3}{R}"), Cost::Tap],
            vec![],
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::Replace {
                    event: ProposedEvent::damage_dealt(
                        ObjectFilter::in_zone(FilterZone::Any).you_control(),
                        None,
                        Some(Who::Opponent),
                    ),
                    instead: Instead::Double,
                },
            ),
        )
        .with_text("{3}{R}, {T}: If a source you control would deal damage to an opponent this turn, it deals double that damage to that player instead."),
    )
}
