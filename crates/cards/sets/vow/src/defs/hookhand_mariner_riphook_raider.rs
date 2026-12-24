use crate::ids::HOOKHAND_MARINER_RIPHOOK_RAIDER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Hookhand Mariner: Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Riphook Raider: This creature can't be blocked by creatures with power 2 or less.
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOOKHAND_MARINER_RIPHOOK_RAIDER,
        "Hookhand Mariner",
        "{3}{G}",
        &["Human", "Werewolf"],
        4,
        4,
    )
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            HOOKHAND_MARINER_RIPHOOK_RAIDER,
            "Riphook Raider",
            "",
            &["Werewolf"],
            6,
            4,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
        }))
        .with_ability(Ability::nightbound()),
    )
}
