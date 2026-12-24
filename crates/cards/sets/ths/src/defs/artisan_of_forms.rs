use crate::ids::ARTISAN_OF_FORMS;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Artisan of Forms: Heroic — Whenever you cast a spell that targets this creature, you may have this creature become a copy of target creature, except it has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARTISAN_OF_FORMS,
        "Artisan of Forms",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions::default(),
                    keep_this_ability: true,
                    until_end_of_turn: false,
                }),
            },
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, you may have this creature become a copy of target creature, except it has this ability."),
    )
}
