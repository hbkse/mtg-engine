use crate::ids::PHANTASMAL_IMAGE;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Phantasmal Image: You may have this creature enter as a copy of any creature on the battlefield, except it's an Illusion in addition to its other types and it has "When this creature becomes the target of a spell or ability, sacrifice it."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTASMAL_IMAGE,
        "Phantasmal Image",
        "{1}{U}",
        &["Illusion"],
        0,
        0,
    )
    // Rules 707.9a / 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            add_subtypes: vec!["Illusion".to_string()],
            add_abilities: vec![
                Ability::triggered(
                    Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
                    vec![],
                    Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
                )
                .with_text(
                    "When this creature becomes the target of a spell or ability, sacrifice it.",
                ),
            ],
            ..Default::default()
        },
        then: None,
    }))
}
