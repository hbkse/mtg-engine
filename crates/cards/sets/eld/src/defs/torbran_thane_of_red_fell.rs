use crate::ids::TORBRAN_THANE_OF_RED_FELL;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Torbran, Thane of Red Fell: If a red source you control would deal damage to an opponent or a permanent an opponent controls, it deals that much damage plus 2 instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORBRAN_THANE_OF_RED_FELL,
        "Torbran, Thane of Red Fell",
        "{1}{R}{R}{R}",
        &["Dwarf", "Noble"],
        2,
        4,
    )
    .legendary()
    // Rule 614.1a: a replacement effect that modifies the damage.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: ObjectFilter::in_zone(FilterZone::Any)
                .you_control()
                .color(Color::Red),
            opponents_only: true,
            to_player: None,
            combat: None,
        },
        instead: Instead::plus(2),
    }))
}
