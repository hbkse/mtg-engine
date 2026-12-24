use crate::helpers::*;
use crate::ids::GARRUK_CURSE_BREAKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Garruk, Curse Breaker: Whenever a creature you control with power 4 or greater enters, draw a card.
// +2: Untap up to two target lands.
// −3: Create a 4/4 green Beast creature token with trample.
// −4: Until your next turn, whenever one or more creatures attack one of your opponents, those creatures get +2/+2 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GARRUK_CURSE_BREAKER,
        "Garruk, Curse Breaker",
        "{3}{G}{G}",
        "Garruk",
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control().min_power(4)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control with power 4 or greater enters, draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            2,
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .optional(),
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .optional(),
            ],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("+2: Untap up to two target lands."),
    )
    .with_ability(
        Ability::loyalty(-3, vec![], Effect::create_tokens(token("fra", token_ids::BEAST_4_4_GREEN_TRAMPLE), 1))
            .with_text("−3: Create a 4/4 green Beast creature token with trample."),
    )
    .with_ability(
        // Rule 603.7b: a delayed triggered ability with a stated
        // duration.
        Ability::loyalty(-4, vec![], {
            let those = Objects::Matching(
                ObjectFilter::creature()
                    .attacking_player(ControllerFilter::TriggeringPlayer),
            );
            Effect::Delayed {
                at: DelayedAt::WheneverUntilYourNextTurn(Box::new(Trigger::AttacksPlayer {
                    attacker: Who::Any,
                    defender: Who::Opponent,
                })),
                effect: Box::new(Effect::seq(vec![
                    Effect::Pump {
                        what: those.clone(),
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(2),
                    },
                    Effect::gain_keyword(those, Trample),
                ])), targets: vec![], this_turn: false,
            }
        })
        .with_text("−4: Until your next turn, whenever one or more creatures attack one of your opponents, those creatures get +2/+2 and gain trample until end of turn."),
    )
}
