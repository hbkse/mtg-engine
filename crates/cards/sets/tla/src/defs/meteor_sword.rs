use crate::ids::METEOR_SWORD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Meteor Sword: When this Equipment enters, destroy target permanent.
// Equipped creature gets +3/+3.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(METEOR_SWORD, "Meteor Sword", "{7}", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this Equipment enters, destroy target permanent."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
}
