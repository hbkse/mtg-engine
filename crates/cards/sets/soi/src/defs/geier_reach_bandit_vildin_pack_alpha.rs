use crate::helpers::*;
use crate::ids::GEIER_REACH_BANDIT_VILDIN_PACK_ALPHA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Geier Reach Bandit: Haste
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Vildin-Pack Alpha: Whenever a Werewolf you control enters, you may transform it.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEIER_REACH_BANDIT_VILDIN_PACK_ALPHA,
        "Geier Reach Bandit",
        "{2}{R}",
        &["Human", "Rogue", "Werewolf"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            GEIER_REACH_BANDIT_VILDIN_PACK_ALPHA,
            "Vildin-Pack Alpha",
            "",
            &["Werewolf"],
            4,
            3,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().subtype("Werewolf").you_control()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Transform(Objects::Triggering)),
                },
            )
            .with_text("Whenever a Werewolf you control enters, you may transform it."),
        )
        .with_ability(werewolf_transform_back()),
    )
}
