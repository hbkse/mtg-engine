use crate::helpers::*;
use crate::ids::DOMINARIAS_JUDGMENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dominaria's Judgment: Until end of turn, creatures you control gain protection from white if you control a Plains, from blue if you control an Island, from black if you control a Swamp, from red if you control a Mountain, and from green if you control a Forest.
pub fn card() -> CardDefinition {
    // Rules 608.2h, 611.2c: the lands and the creatures are read once, as
    // the spell resolves.
    let protection = |land: &str, color: Color| {
        Effect::when(
            you_control_one(ObjectFilter::permanent().subtype(land).you_control()),
            Effect::gain_ability(
                Objects::Matching(creatures_you_control()),
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(color)),
            ),
        )
    };
    CardDefinition::instant(DOMINARIAS_JUDGMENT, "Dominaria's Judgment", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            protection("Plains", Color::White),
            protection("Island", Color::Blue),
            protection("Swamp", Color::Black),
            protection("Mountain", Color::Red),
            protection("Forest", Color::Green),
        ]),
    )
}
