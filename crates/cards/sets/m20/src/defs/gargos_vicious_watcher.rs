use crate::helpers::*;
use crate::ids::GARGOS_VICIOUS_WATCHER;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Gargos, Vicious Watcher: Vigilance
// Hydra spells you cast cost {4} less to cast.
// Whenever a creature you control becomes the target of a spell, Gargos fights up to one target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARGOS_VICIOUS_WATCHER,
        "Gargos, Vicious Watcher",
        "{3}{G}{G}{G}",
        &["Hydra"],
        8,
        7,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Hydra"),
        amount: 4,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(creatures_you_control())
                    .by(Who::Any)
                    .with(EventPredicate::TargetedByAbility(false)),
            ),
            vec![
                TargetSpec::object(
                    ObjectFilter::creature().with(!Predicate::Controller(ControllerFilter::You)),
                )
                .optional(),
            ],
            // Rule 701.14a.
            Effect::Fight {
                a: Objects::This,
                b: Objects::Target(0),
            },
        )
        .with_text("Whenever a creature you control becomes the target of a spell, Gargos fights up to one target creature you don't control."),
    )
}
