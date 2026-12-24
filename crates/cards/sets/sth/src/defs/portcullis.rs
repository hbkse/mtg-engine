use crate::helpers::*;
use crate::ids::PORTCULLIS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Portcullis: Whenever a creature enters, if there are two or more other creatures on the battlefield, exile that creature. Return that card to the battlefield under its owner's control when this artifact leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PORTCULLIS, "Portcullis", "{4}")
        // Rules 603.4, 603.7: the delayed trigger is created only by an exile this
        // ability made, and never fires if this artifact has already left.
        .with_ability(
            Ability::triggered_if(
                Trigger::enters(ObjectFilter::creature()),
                Condition::AmountAtLeast {
                    amount: count(ObjectFilter::creature().other_than(Objects::Triggering)),
                    n: 2,
                },
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::Triggering).named("exiled"),
                    Effect::delayed(
                        DelayedAt::NextTime(Box::new(Trigger::this_leaves())),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                    ),
                ]),
            )
            .with_text("Whenever a creature enters, if there are two or more other creatures on the battlefield, exile that creature. Return that card to the battlefield under its owner's control when this artifact leaves the battlefield."),
        )
}
