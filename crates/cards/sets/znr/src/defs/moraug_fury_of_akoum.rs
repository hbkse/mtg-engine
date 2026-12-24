use crate::helpers::*;
use crate::ids::MORAUG_FURY_OF_AKOUM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Moraug, Fury of Akoum: Each creature you control gets +1/+0 for each time it has attacked this turn.
// Landfall — Whenever a land you control enters, if it's your main phase, there's an additional combat phase after this phase. At the beginning of that combat, untap all creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORAUG_FURY_OF_AKOUM,
        "Moraug, Fury of Akoum",
        "{4}{R}{R}",
        &["Minotaur", "Warrior"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control(),
        power: Amount::count_this_turn(
            EventFilter::new(EventKind::Attacked)
                .object(ObjectFilter::creature().with(Predicate::Affected)),
        ),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        Ability::triggered_if(
            landfall(),
            Condition::All(vec![
                Condition::YourTurn,
                Condition::Any(vec![
                    Condition::DuringStep(Step::PrecombatMain),
                    Condition::DuringStep(Step::PostcombatMain),
                ]),
            ]),
            vec![],
            Effect::seq(vec![
                Effect::additional_combat_phase(),
                // Rules 500.8 / 603.7a: at the beginning of that combat.
                Effect::delayed(
                    DelayedAt::BeginningOfAddedCombat(None),
                    Effect::Untap(Objects::Matching(creatures_you_control())),
                ),
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, if it's your main phase, there's an additional combat phase after this phase. At the beginning of that combat, untap all creatures you control."),
    )
}
