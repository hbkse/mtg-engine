use crate::helpers::*;
use crate::ids::SALTSKITTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Saltskitter: Whenever another creature enters, exile this creature. Return this creature to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SALTSKITTER, "Saltskitter", "{3}{W}", &["Wurm"], 3, 4).with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                // Rule 603.7c: "it" is the card just exiled.
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }),
            ]),
        )
        .with_text("Whenever another creature enters, exile this creature. Return this creature to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
