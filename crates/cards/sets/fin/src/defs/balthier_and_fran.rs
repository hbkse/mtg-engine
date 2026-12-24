use crate::ids::BALTHIER_AND_FRAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Balthier and Fran: Reach
// Vehicles you control get +1/+1 and have reach and vigilance.
// Whenever a Vehicle crewed by Balthier and Fran this turn attacks, if it's the first combat phase of the turn, you may pay {1}{R}{G}. If you do, after this phase, there is an additional combat phase.
pub fn card() -> CardDefinition {
    let vehicles = || ObjectFilter::permanent().subtype("Vehicle").you_control();
    CardDefinition::creature(
        BALTHIER_AND_FRAN,
        "Balthier and Fran",
        "{1}{R}{G}",
        &["Human", "Rabbit"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::anthem(vehicles(), 1, 1))
    .with_ability(Ability::grant(vehicles(), Keyword::Reach))
    .with_ability(Ability::grant(vehicles(), Keyword::Vigilance))
    .with_ability(
        // Rule 603.4: the first combat phase is the one whose beginning of
        // combat step is the only one this turn.
        Ability::triggered_if(
            Trigger::attacks(
                ObjectFilter::permanent()
                    .subtype("Vehicle")
                    .crewed_by_source(),
            ),
            Condition::AmountEquals {
                amount: Amount::count_this_turn(
                    EventFilter::new(EventKind::StepBegan)
                        .with(EventPredicate::Step(Step::BeginningOfCombat)),
                ),
                n: 1,
            },
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: ManaCost::parse("{1}{R}{G}").unwrap(),
                    life: 0,
                },
                // Rule 500.8.
                then: Some(Box::new(Effect::additional_combat_phase())),
                otherwise: None,
            },
        )
        .with_text("Whenever a Vehicle crewed by Balthier and Fran this turn attacks, if it's the first combat phase of the turn, you may pay {1}{R}{G}. If you do, after this phase, there is an additional combat phase."),
    )
}
