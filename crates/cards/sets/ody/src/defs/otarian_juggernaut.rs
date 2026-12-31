use crate::helpers::*;
use crate::ids::OTARIAN_JUGGERNAUT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Otarian Juggernaut: This creature can't be blocked by Walls.
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +3/+0 and attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OTARIAN_JUGGERNAUT,
        "Otarian Juggernaut",
        "{4}",
        &["Juggernaut"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::permanent().subtype("Wall")),
    }))
    .with_ability(threshold_pump(3, 0))
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        },
    ))
}
