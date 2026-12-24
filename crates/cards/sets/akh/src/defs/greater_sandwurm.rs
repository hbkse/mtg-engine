use crate::ids::GREATER_SANDWURM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Greater Sandwurm: This creature can't be blocked by creatures with power 2 or less.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREATER_SANDWURM,
        "Greater Sandwurm",
        "{5}{G}{G}",
        &["Wurm"],
        7,
        7,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
    .with_ability(Ability::cycling("{2}"))
}
