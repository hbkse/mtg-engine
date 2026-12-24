use crate::helpers::*;
use crate::ids::JYOTI_MOAG_ANCIENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Jyoti, Moag Ancient: When Jyoti enters, create a 1/1 green Forest Dryad land creature token for each time you've cast your commander from the command zone this game. (They're affected by summoning sickness.)
// At the beginning of each combat, land creatures you control get +X/+X until end of turn, where X is Jyoti's power.
pub fn card() -> CardDefinition {
    // Rule 107.1b: a negative X is 0. Computed once, as it resolves.
    let x = || {
        Amount::at_least_zero(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        })
    };
    CardDefinition::creature(
        JYOTI_MOAG_ANCIENT,
        "Jyoti, Moag Ancient",
        "{2}{G}{U}",
        &["Elemental"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("m3c", token_ids::FOREST_DRYAD),
            Amount::times_commander_cast(),
        ))
        .with_text("When Jyoti enters, create a 1/1 green Forest Dryad land creature token for each time you've cast your commander from the command zone this game."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            vec![],
            Effect::Pump {
                what: Objects::Matching(
                    creatures_you_control().with(Predicate::Type(vec![CardType::Land])),
                ),
                power: x(),
                toughness: x(),
            },
        )
        .with_text("At the beginning of each combat, land creatures you control get +X/+X until end of turn, where X is Jyoti's power."),
    )
}
