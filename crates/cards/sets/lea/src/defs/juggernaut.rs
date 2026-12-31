use crate::ids::JUGGERNAUT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Juggernaut: This creature attacks each combat if able. This creature can't be blocked by Walls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JUGGERNAUT, "Juggernaut", "{4}", &["Juggernaut"], 5, 3)
        .also_type(Artifact)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::permanent().subtype("Wall")),
        }))
}
