use crate::ids::MIRROR_GALLERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mirror Gallery: The "legend rule" doesn't apply.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIRROR_GALLERY, "Mirror Gallery", "{5}").with_ability(Ability::Static(
        StaticAbility::LegendRuleDoesntApply {
            filter: ObjectFilter::permanent(),
        },
    ))
}
