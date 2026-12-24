use crate::ids::BLIGHTBEETLE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Blightbeetle: Protection from green (This creature can't be blocked, targeted, dealt damage, enchanted, or equipped by anything green.)
// Creatures your opponents control can't have +1/+1 counters put on them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLIGHTBEETLE, "Blightbeetle", "{1}{B}", &["Insect"], 1, 1)
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Green),
        ))
        // Rule 122.6: only +1/+1 counters.
        .with_ability(Ability::Static(StaticAbility::cant_have_counters(
            ObjectFilter::creature().opponent_controls(),
            Some(CounterKind::PlusOnePlusOne),
        )))
}
