use crate::helpers::*;
use crate::ids::TASKMASTER_MERCENARY_MIMIC;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Creature, Supertype::Legendary};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Taskmaster, Mercenary Mimic: Photographic Reflexes — At the beginning of your first main phase, until your next turn, Taskmaster becomes a copy of up to one target creature on the battlefield or creature card in a graveyard, except his name is Taskmaster, Mercenary Mimic and he's a legendary Human Mercenary Villain creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TASKMASTER_MERCENARY_MIMIC,
        "Taskmaster, Mercenary Mimic",
        "{2}{U}{B}",
        &["Human", "Mercenary", "Villain"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![TargetSpec::object(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::creature(),
                ObjectFilter::card_in_graveyard().with_type(Creature),
            ]))
            .optional()],
            // Rules 707.2, 707.9b, 611.2b: the copy's exceptions are part of
            // its copiable values, and it lasts until his controller's next turn.
            Effect::UntilYourNextTurn(Box::new(Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::Target(0),
                except: CopyExceptions {
                    name: Some("Taskmaster, Mercenary Mimic".into()),
                    set_types: Some(vec![Creature]),
                    set_subtypes: Some(strings(&["Human", "Mercenary", "Villain"])),
                    add_supertypes: vec![Legendary],
                    ..Default::default()
                },
                keep_this_ability: false,
                until_end_of_turn: true,
            })),
        )
        .with_text("Photographic Reflexes — At the beginning of your first main phase, until your next turn, Taskmaster becomes a copy of up to one target creature on the battlefield or creature card in a graveyard, except his name is Taskmaster, Mercenary Mimic and he's a legendary Human Mercenary Villain creature."),
    )
}
