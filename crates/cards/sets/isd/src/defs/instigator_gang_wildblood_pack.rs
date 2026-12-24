use crate::helpers::*;
use crate::ids::INSTIGATOR_GANG_WILDBLOOD_PACK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Instigator Gang: Attacking creatures you control get +1/+0.
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Wildblood Pack: Trample
// Attacking creatures you control get +3/+0.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSTIGATOR_GANG_WILDBLOOD_PACK,
        "Instigator Gang",
        "{3}{R}",
        &["Human", "Werewolf"],
        2,
        3,
    )
    .with_ability(Ability::anthem(creatures_you_control().attacking(), 1, 0))
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            INSTIGATOR_GANG_WILDBLOOD_PACK,
            "Wildblood Pack",
            "",
            &["Werewolf"],
            5,
            5,
        )
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::anthem(creatures_you_control().attacking(), 3, 0))
        .with_ability(werewolf_transform_back()),
    )
}
