use crate::helpers::instant_or_sorcery_spell;
use crate::ids::BILL_POTTS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bill Potts: Whenever you cast an instant or sorcery spell that targets only Bill Potts or activate an ability that targets only Bill Potts, copy that spell or ability. You may choose new targets for the copy. This ability triggers only once each turn.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    let this = ObjectFilter::attached_self;
    CardDefinition::creature(BILL_POTTS, "Bill Potts", "{3}{R}", &["Human"], 2, 4)
        .legendary()
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::AnyOf(vec![
                    Trigger::casts(Who::You, instant_or_sorcery_spell().targets_only(this())),
                    // Rule 115.9c: none of its targets is anything else.
                    Trigger::On(
                        EventFilter::new(EventKind::AbilityActivated)
                            .by(Who::You)
                            .with(EventPredicate::Targets {
                                objects: Some(this()),
                                players: None,
                            })
                            .without(EventPredicate::Targets {
                                objects: Some(ObjectFilter::in_zone(FilterZone::Any).other()),
                                players: Some(Who::Any),
                            }),
                    ),
                ]),
                vec![],
                // Each copy instruction finds only its own kind: a spell cast
                // is what the event was about, an ability its other object.
                Effect::seq(vec![
                    Effect::copy_spell(Objects::Triggering),
                    Effect::CopyAbility {
                        target: Objects::TriggeringOther,
                    },
                ]),
            )
            .with_text("Whenever you cast an instant or sorcery spell that targets only Bill Potts or activate an ability that targets only Bill Potts, copy that spell or ability. You may choose new targets for the copy. This ability triggers only once each turn."),
        )
        .with_keywords(&[Keyword::DoctorsCompanion])
}
