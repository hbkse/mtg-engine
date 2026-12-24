use crate::helpers::*;
use crate::ids::PALADIN_OF_ATONEMENT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::turn::Step;

// Paladin of Atonement: At the beginning of each upkeep, if you lost life last turn, put a +1/+1 counter on this creature.
// When this creature dies, you gain life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PALADIN_OF_ATONEMENT,
        "Paladin of Atonement",
        "{1}{W}",
        &["Vampire", "Knight"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            Condition::Happened {
                event: EventFilter::life_lost(Who::You),
                window: Window::LastTurn,
            },
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("At the beginning of each upkeep, if you lost life last turn, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            // Rule 608.2h: its toughness as it last existed.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("When this creature dies, you gain life equal to its toughness."),
    )
}
