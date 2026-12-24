use crate::helpers::*;
use crate::ids::CLOAKWOOD_SWARMKEEPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Cloakwood Swarmkeeper: Gathered Swarm — Whenever one or more tokens you control enter, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOAKWOOD_SWARMKEEPER, "Cloakwood Swarmkeeper", "{G}", &["Elf", "Ranger"], 1, 1)
        .with_ability(
            Ability::triggered(
                // Rule 603.2c: once for the simultaneous event.
                Trigger::OneOrMore(EventFilter::enters(
                    ObjectFilter::permanent().token(true).you_control(),
                )),
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("Gathered Swarm — Whenever one or more tokens you control enter, put a +1/+1 counter on this creature."),
        )
}
