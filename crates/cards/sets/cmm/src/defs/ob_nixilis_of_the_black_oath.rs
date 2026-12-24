use crate::helpers::*;
use crate::ids::OB_NIXILIS_OF_THE_BLACK_OATH;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ob Nixilis of the Black Oath: +2: Each opponent loses 1 life. You gain life equal to the life lost this way.
// −2: Create a 5/5 black Demon creature token with flying. You lose 2 life.
// −8: You get an emblem with "{1}{B}, Sacrifice a creature: You gain X life and draw X cards, where X is the sacrificed creature's power."
// Ob Nixilis of the Black Oath can be your commander.
pub fn card() -> CardDefinition {
    let power = || Amount::Aggregate {
        over: Objects::PaidForCost,
        what: Aggregate::TotalPowerAsLastExisted,
    };
    CardDefinition::planeswalker(OB_NIXILIS_OF_THE_BLACK_OATH, "Ob Nixilis of the Black Oath", "{3}{B}{B}", "Nixilis", 3)
    .legendary()
    .with_ability(Ability::loyalty(2, vec![], drain(1)).with_text("+2: Each opponent loses 1 life. You gain life equal to the life lost this way."))
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("c14", token_ids::DEMON_5_5_BLACK), 1),
                lose(2, PlayerRef::Controller),
            ]),
        )
        .with_text("−2: Create a 5/5 black Demon creature token with flying. You lose 2 life."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![
                    Ability::activated(
                        vec![
                            mana("{1}{B}"),
                            Cost::SacrificeMatching(creatures_you_control()),
                        ],
                        vec![],
                        // The sacrificed creature as it last existed (608.2h).
                        Effect::seq(vec![
                            Effect::GainLife {
                                player: PlayerRef::Controller,
                                amount: power(),
                            },
                            Effect::DrawCards {
                                player: PlayerRef::Controller,
                                count: power(),
                            },
                        ]),
                    )
                    .with_text("{1}{B}, Sacrifice a creature: You gain X life and draw X cards, where X is the sacrificed creature's power."),
                ],
            },
        )
        .with_text("−8: You get an emblem with \"{1}{B}, Sacrifice a creature: You gain X life and draw X cards, where X is the sacrificed creature's power.\""),
    )
}
