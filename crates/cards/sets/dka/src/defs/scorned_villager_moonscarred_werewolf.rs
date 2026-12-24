use crate::helpers::*;
use crate::ids::SCORNED_VILLAGER_MOONSCARRED_WEREWOLF;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{Color, ManaType};

// Scorned Villager: {T}: Add {G}.
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Moonscarred Werewolf: Vigilance
// {T}: Add {G}{G}.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCORNED_VILLAGER_MOONSCARRED_WEREWOLF,
        "Scorned Villager",
        "{1}{G}",
        &["Human", "Werewolf"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            SCORNED_VILLAGER_MOONSCARRED_WEREWOLF,
            "Moonscarred Werewolf",
            "",
            &["Werewolf"],
            2,
            2,
        )
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
        ))
        .with_ability(werewolf_transform_back()),
    )
}
