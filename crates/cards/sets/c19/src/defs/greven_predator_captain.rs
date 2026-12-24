use crate::ids::GREVEN_PREDATOR_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Greven, Predator Captain: Menace
// Greven gets +X/+0, where X is the amount of life you've lost this turn.
// Whenever Greven attacks, you may sacrifice another creature. If you do, you draw cards equal to that creature's power and you lose life equal to that creature's toughness.
pub fn card() -> CardDefinition {
    let its = |what: Quantity| Amount::Quantity {
        of: Objects::named("paid"),
        what,
    };
    CardDefinition::creature(
        GREVEN_PREDATOR_CAPTAIN,
        "Greven, Predator Captain",
        "{3}{B}{R}",
        &["Phyrexian", "Human", "Warrior"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::SumEvents {
            event: EventFilter::life_lost(Who::You),
            window: Window::ThisTurn,
        },
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature().other(),
                },
                // Rule 608.2h: its power and toughness as it last existed.
                then: Some(Box::new(Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: its(Quantity::Power),
                    },
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: its(Quantity::Toughness),
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever Greven attacks, you may sacrifice another creature. If you do, you draw cards equal to that creature's power and you lose life equal to that creature's toughness."),
    )
}
