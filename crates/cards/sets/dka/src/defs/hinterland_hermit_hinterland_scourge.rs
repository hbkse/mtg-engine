use crate::helpers::*;
use crate::ids::HINTERLAND_HERMIT_HINTERLAND_SCOURGE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Hinterland Hermit: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Hinterland Scourge: This creature must be blocked if able.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HINTERLAND_HERMIT_HINTERLAND_SCOURGE,
        "Hinterland Hermit",
        "{1}{R}",
        &["Human", "Werewolf"],
        2,
        1,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            HINTERLAND_HERMIT_HINTERLAND_SCOURGE,
            "Hinterland Scourge",
            "",
            &["Werewolf"],
            3,
            2,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::must_be_blocked_if_able(),
        }))
        .with_ability(werewolf_transform_back()),
    )
}
