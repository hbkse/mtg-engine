use crate::ids::STRIP_BARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Strip Bare: Destroy all Auras and Equipment attached to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STRIP_BARE, "Strip Bare", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent()
                .subtype("Aura")
                .subtype("Equipment")
                .attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
        )),
    )
}
