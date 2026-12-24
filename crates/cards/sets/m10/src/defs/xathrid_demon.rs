use crate::helpers::*;
use crate::ids::XATHRID_DEMON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Xathrid Demon: Flying, trample
// At the beginning of your upkeep, sacrifice a creature other than this creature, then each opponent loses life equal to the sacrificed creature's power. If you can't sacrifice a creature, tap this creature and you lose 7 life.
pub fn card() -> CardDefinition {
    let others = || ObjectFilter::creature().you_control().other();
    CardDefinition::creature(
        XATHRID_DEMON,
        "Xathrid Demon",
        "{3}{B}{B}{B}",
        &["Demon"],
        7,
        7,
    )
    .with_keywords(&[Flying, Trample])
    .with_ability(
        // Rule 701.21a: "if you can't" is having no other creature to
        // sacrifice.
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(others()),
                    n: 1,
                },
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Controller,
                        filter: others(),
                        count: Amount::Fixed(1),
                    }.named("sacrificed"),
                    // Rule 608.2h: its power as it last existed.
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::Quantity {
                            of: Objects::named("sacrificed"),
                            what: Quantity::Power,
                        },
                    },
                ]),
                Effect::seq(vec![
                    Effect::Tap(Objects::This),
                    lose(7, PlayerRef::Controller),
                ]),
            ),
        )
        .with_text("At the beginning of your upkeep, sacrifice a creature other than this creature, then each opponent loses life equal to the sacrificed creature's power. If you can't sacrifice a creature, tap this creature and you lose 7 life."),
    )
}
