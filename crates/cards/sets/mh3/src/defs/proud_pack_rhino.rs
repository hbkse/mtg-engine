use crate::helpers::*;
use crate::ids::PROUD_PACK_RHINO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Proud Pack-Rhino: When this creature enters, choose one —
// • Put a shield counter on target permanent. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// • Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PROUD_PACK_RHINO, "Proud Pack-Rhino", "{2}{W}", &["Rhino"], 3, 3)
        .with_ability(
            Ability::triggered_modal(
                Trigger::this_enters(),
                None,
                vec![
                    (
                        vec![TargetSpec::object(ObjectFilter::permanent())],
                        put_counters(Objects::Target(0), CounterKind::shield(), 1),
                    ),
                    (vec![], Effect::Proliferate),
                ],
                false,
            )
            .with_text("When this creature enters, choose one —\n• Put a shield counter on target permanent. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)\n• Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
        )
}
