use crate::helpers::*;
use crate::ids::SOULHERDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Soulherder: Whenever a creature is exiled from the battlefield, put a +1/+1 counter on this creature.
// At the beginning of your end step, you may exile another target creature you control, then return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOULHERDER, "Soulherder", "{1}{W}{U}", &["Spirit"], 1, 1)
    .with_ability(
        Ability::triggered(
            // Judged as it last existed on the battlefield (rule 603.10a).
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Exile)
                    .object(ObjectFilter::creature()),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a creature is exiled from the battlefield, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // Rule 400.7: the returned card is a new object.
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ])),
            },
        )
        .with_text("At the beginning of your end step, you may exile another target creature you control, then return that card to the battlefield under its owner's control."),
    )
}
