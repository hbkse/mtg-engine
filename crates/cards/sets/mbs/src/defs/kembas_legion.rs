use crate::helpers::*;
use crate::ids::KEMBAS_LEGION;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kemba's Legion: Vigilance
// This creature can block an additional creature each combat for each Equipment attached to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEMBAS_LEGION,
        "Kemba's Legion",
        "{5}{W}{W}",
        &["Cat", "Soldier"],
        4,
        6,
    )
    .with_keywords(&[Keyword::Vigilance])
    // Rule 509.1a: counted as blockers are declared.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlockAdditional(count(
            ObjectFilter::permanent()
                .subtype("Equipment")
                .attached_to_this(),
        )),
    }))
}
