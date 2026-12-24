use crate::helpers::*;
use crate::ids::HANWEIR_WATCHKEEP_BANE_OF_HANWEIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Hanweir Watchkeep: Defender
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Bane of Hanweir: This creature attacks each combat if able.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HANWEIR_WATCHKEEP_BANE_OF_HANWEIR,
        "Hanweir Watchkeep",
        "{2}{R}",
        &["Human", "Warrior", "Werewolf"],
        1,
        5,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            HANWEIR_WATCHKEEP_BANE_OF_HANWEIR,
            "Bane of Hanweir",
            "",
            &["Werewolf"],
            5,
            5,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(werewolf_transform_back()),
    )
}
