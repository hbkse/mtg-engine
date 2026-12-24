use crate::helpers::*;
use crate::ids::BANE_OF_PROGRESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::object::CounterKind;

// Bane of Progress: When this creature enters, destroy all artifacts and enchantments. Put a +1/+1 counter on this creature for each permanent destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BANE_OF_PROGRESS, "Bane of Progress", "{4}{G}{G}", &["Elemental"], 2, 2)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Destroy(Objects::Matching(artifact_or_enchantment())),
                // Rule 701.8b: those destroyed, wherever they went; not one
                // that regenerated or has indestructible.
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::CountEvents {
                        event: EventFilter::new(EventKind::Destroyed),
                        window: Window::ThisResolution,
                    },
                },
            ]))
            .with_text("When this creature enters, destroy all artifacts and enchantments. Put a +1/+1 counter on this creature for each permanent destroyed this way."),
        )
}
