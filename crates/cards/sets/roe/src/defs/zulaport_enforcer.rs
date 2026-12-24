use crate::ids::ZULAPORT_ENFORCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Zulaport Enforcer: Level up {4} ({4}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-2
// 3/3
// LEVEL 3+
// 5/5
// This creature can't be blocked except by black creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZULAPORT_ENFORCER,
        "Zulaport Enforcer",
        "{B}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::level_up("{4}"))
    .level_band(1, Some(2), 3, 3, vec![])
    .level_band(
        3,
        None,
        5,
        5,
        vec![Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature().not_color(Color::Black),
            ),
        })],
    )
}
