use crate::ids::CAPTAIN_MARVEL_SHOOTING_STAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Captain Marvel, Shooting Star: Flying
// Whenever Captain Marvel enters or attacks, exile up to one target creature. That creature's controller gains life equal to its power.
// Whenever a creature other than Captain Marvel is exiled from the battlefield, you gain life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_MARVEL_SHOOTING_STAR,
        "Captain Marvel, Shooting Star",
        "{5}{W}{W}",
        &["Human", "Kree", "Hero"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::creature().optional()],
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
        )
        .with_text("Whenever Captain Marvel enters or attacks, exile up to one target creature. That creature's controller gains life equal to its power."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.10a: it looks back at the creature as it last existed.
            Trigger::On(
                EventFilter::leaves_battlefield(ObjectFilter::creature().other())
                    .to(FilterZone::Exile),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever a creature other than Captain Marvel is exiled from the battlefield, you gain life equal to its power."),
    )
}
