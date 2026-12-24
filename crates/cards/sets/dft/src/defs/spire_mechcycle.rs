use crate::helpers::*;
use crate::ids::SPIRE_MECHCYCLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Spire Mechcycle: Haste
// Exhaust — Tap another untapped Mount or Vehicle you control: This Vehicle becomes an artifact creature. Put a +1/+1 counter on it for each Mount and/or Vehicle you control other than this Vehicle. (Activate each exhaust ability only once.)
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPIRE_MECHCYCLE, "Spire Mechcycle", "{4}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 4)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::exhaust(
                vec![Cost::tap_matching(mount_or_vehicle().you_control().other(), 1)],
                vec![],
                Effect::seq(vec![
                    // Rule 611.2a: no duration, so it lasts while the
                    // Vehicle stays on the battlefield.
                    becomes_artifact_creature(Objects::This, false),
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: count(mount_or_vehicle().you_control().other()),
                    },
                ]),
                false,
            )
            .with_text("Exhaust — Tap another untapped Mount or Vehicle you control: This Vehicle becomes an artifact creature. Put a +1/+1 counter on it for each Mount and/or Vehicle you control other than this Vehicle."),
        )
        .with_ability(Ability::crew(2))
}
