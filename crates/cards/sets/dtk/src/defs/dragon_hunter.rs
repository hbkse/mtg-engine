use crate::ids::DRAGON_HUNTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Dragon Hunter: Protection from Dragons
// This creature can block Dragons as though it had reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGON_HUNTER,
        "Dragon Hunter",
        "{W}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Dragon"),
    ))
    // Rules 702.17b, 509.1b.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlockAsThoughReach(ObjectFilter::permanent().subtype("Dragon")),
    }))
}
