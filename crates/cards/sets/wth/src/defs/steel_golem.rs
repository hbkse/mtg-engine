use crate::ids::STEEL_GOLEM;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Steel Golem: You can't cast creature spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEEL_GOLEM, "Steel Golem", "{3}", &["Golem"], 3, 4)
        .also_type(Artifact)
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().with_type(Creature),
            casters: Who::You,
        }))
}
