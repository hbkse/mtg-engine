use crate::ids::SCAVENGING_SCARAB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Scavenging Scarab: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCAVENGING_SCARAB,
        "Scavenging Scarab",
        "{3}{B}",
        &["Insect"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
