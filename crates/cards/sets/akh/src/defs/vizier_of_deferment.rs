use crate::helpers::*;
use crate::ids::VIZIER_OF_DEFERMENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Vizier of Deferment: Flash
// When this creature enters, you may exile target creature if it attacked or blocked this turn. Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let fought = ObjectFilter::creature().any_of(vec![
        ObjectFilter::creature().attacked_this_turn(),
        ObjectFilter::creature()
            .events_this_turn(EventFilter::new(EventKind::Blocks), EventRole::Object),
    ]);
    CardDefinition::creature(
        VIZIER_OF_DEFERMENT,
        "Vizier of Deferment",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: fought,
                    },
                    Effect::seq(vec![
                        Effect::exile(Objects::Target(0)).named("exiled"),
                        // Rule 603.7c: the exiled card, fixed now.
                        at_next_end_step(Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }),
                    ]),
                )),
            },
        )
        .with_text("When this creature enters, you may exile target creature if it attacked or blocked this turn. Return that card to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
