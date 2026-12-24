use crate::ids::PIRATES_CUTLASS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pirate's Cutlass: When this Equipment enters, attach it to target Pirate you control. Equipped creature gets +2/+1. Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(PIRATES_CUTLASS, "Pirate's Cutlass", "{3}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Pirate").you_control(),
                )],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target Pirate you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
