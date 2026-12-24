use crate::ids::SPINE_OF_ISH_SAH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Spine of Ish Sah: When this artifact enters, destroy target permanent.
// When this artifact is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPINE_OF_ISH_SAH, "Spine of Ish Sah", "{7}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this artifact enters, destroy target permanent."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("When this artifact is put into a graveyard from the battlefield, return it to its owner's hand."),
        )
}
