use crate::helpers::*;
use crate::ids::EMERITUS_OF_TRUCE_SWORDS_TO_PLOWSHARES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Emeritus of Truce: When this creature enters, target player creates a 1/1 white and black Inkling creature token with flying. Then if an opponent controls more creatures than you, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Swords to Plowshares: Exile target creature. Its controller gains life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMERITUS_OF_TRUCE_SWORDS_TO_PLOWSHARES,
        "Emeritus of Truce",
        "{1}{W}{W}",
        &["Cat", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::CreateTokens {
                    player: PlayerRef::Target(0),
                    token: Box::new(token("sos", token_ids::INKLING_1_1_WHITE_BLACK)),
                    count: Amount::Fixed(1),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
                Effect::when(
                    Condition::ForAnyPlayer {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(Condition::AmountAtLeast {
                            amount: Amount::Minus(
                                Box::new(count(ObjectFilter::creature().controlled_by_that_player())),
                                Box::new(count(creatures_you_control())),
                            ),
                            n: 1,
                        }),
                    },
                    Effect::BecomePrepared(Objects::This),
                ),
            ]),
        )
        .with_text("When this creature enters, target player creates a 1/1 white and black Inkling creature token with flying. Then if an opponent controls more creatures than you, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::instant(EMERITUS_OF_TRUCE_SWORDS_TO_PLOWSHARES, "Swords to Plowshares", "{W}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                // Its controller and power as it last existed (608.2h).
                Effect::GainLife {
                    player: PlayerRef::ControllerOfTarget(0),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ]),
        ),
    )
}
