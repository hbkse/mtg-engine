use crate::helpers::*;
use crate::ids::GARRUK_VEILED_BUTCHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Garruk, Veiled Butcher: If a creature an opponent controls would die, exile it instead. +2: Up to one target creature gets -4/-1 until your next turn. −2: Each player sacrifices a creature of their choice. If you sacrificed a creature this way, create a 4/4 green Beast creature token with trample. −3: Each opponent discards two cards. For each opponent who didn't discard two nonland cards this way, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GARRUK_VEILED_BUTCHER,
        "Garruk, Veiled Butcher",
        "{3}{B}{B}",
        "Garruk",
        5,
    )
    .legendary()
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::creature().opponent_controls(),
        },
        instead: Instead::Exile,
    }))
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::creature().optional()],
            Effect::UntilYourNextTurn(Box::new(Effect::pump(0, -4, -1))),
        )
        .with_text("+2: Up to one target creature gets -4/-1 until your next turn."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::creature(),
                    count: mtg_engine_core::effect::Amount::Fixed(1),
                },
                Effect::when(
                    Condition::YouSacrificedThisWay,
                    Effect::create_tokens(token("fra", token_ids::BEAST_4_4_GREEN_TRAMPLE), 1),
                ),
            ]),
        )
        .with_text("−2: Each player sacrifices a creature of their choice. If you sacrificed a creature this way, create a 4/4 green Beast creature token with trample."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::ThatPlayer,
                        count: Some(mtg_engine_core::effect::Amount::Fixed(2)),
                    }
                    .named("discarded"),
                    Effect::when(
                        Condition::Not(Box::new(Condition::AmountAtLeast {
                            amount: Amount::Aggregate {
                                over: Objects::Matching(
                                    ObjectFilter::in_zone(FilterZone::Any)
                                        .not_type(CardType::Land)
                                        .among(Objects::named("discarded")),
                                ),
                                what: Aggregate::Count,
                            },
                            n: 2,
                        })),
                        Effect::draw(1),
                    ),
                ])),
            },
        )
        .with_text("−3: Each opponent discards two cards. For each opponent who didn't discard two nonland cards this way, you draw a card."),
    )
}
