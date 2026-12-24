use crate::helpers::*;
use crate::ids::MIRROR_BOX;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Mirror Box: The "legend rule" doesn't apply to permanents you control.
// Each legendary creature you control gets +1/+1.
// Each nontoken creature you control gets +1/+1 for each other creature you control with the same name as that creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIRROR_BOX, "Mirror Box", "{3}")
        .with_ability(Ability::Static(StaticAbility::LegendRuleDoesntApply {
            filter: ObjectFilter::permanent().you_control(),
        }))
        .with_ability(Ability::anthem(
            creatures_you_control().supertype(Supertype::Legendary),
            1,
            1,
        ))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control().token(false),
            power: same_name_count(),
            toughness: same_name_count(),
        }))
}

/// The number of other creatures you control with the same name as the creature the
/// effect is being applied to (rule 611.3a).
fn same_name_count() -> mtg_engine_core::effect::Amount {
    count(
        creatures_you_control()
            .not_affected()
            .shares(SharedQuality::Name, ObjectFilter::permanent().affected()),
    )
}
