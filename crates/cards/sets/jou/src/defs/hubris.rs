use crate::ids::HUBRIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Hubris: Return target creature and all Auras attached to it to their owners' hands.
pub fn card() -> CardDefinition {
    let that_creature = || ObjectFilter::permanent().with(Predicate::IsTarget(0));
    CardDefinition::instant(HUBRIS, "Hubris", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        // One return, so the creature and its Auras move together.
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::in_zone(FilterZone::Battlefield).any_of(vec![
                that_creature(),
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .attached_to(that_creature()),
            ]),
        )),
    )
}
