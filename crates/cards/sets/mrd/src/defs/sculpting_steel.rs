use crate::ids::SCULPTING_STEEL;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::target::ObjectFilter;

// Sculpting Steel: You may have this artifact enter as a copy of any artifact on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCULPTING_STEEL, "Sculpting Steel", "{3}").with_ability(
        // Rule 707.9: a copy effect as it enters.
        Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::permanent().with_type(Artifact),
            except: CopyExceptions::default(),
            then: None,
        }),
    )
}
