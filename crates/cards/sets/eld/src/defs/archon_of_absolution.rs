use crate::ids::ARCHON_OF_ABSOLUTION;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Archon of Absolution: Flying
// Protection from white (This creature can't be blocked, targeted, dealt damage, enchanted, or equipped by anything white.)
// Creatures can't attack you or planeswalkers you control unless their controller pays {1} for each of those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHON_OF_ABSOLUTION,
        "Archon of Absolution",
        "{3}{W}",
        &["Archon"],
        3,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
    .with_ability(Ability::Static(
        StaticAbility::cost_to_attack(
            ObjectFilter::creature(),
            Who::You,
            ManaCost::parse("{1}").unwrap(),
        )
        .or_planeswalkers(),
    ))
}
