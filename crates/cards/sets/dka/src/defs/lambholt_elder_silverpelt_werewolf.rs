use crate::helpers::*;
use crate::ids::LAMBHOLT_ELDER_SILVERPELT_WEREWOLF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Lambholt Elder: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Silverpelt Werewolf: Whenever this creature deals combat damage to a player, draw a card.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAMBHOLT_ELDER_SILVERPELT_WEREWOLF,
        "Lambholt Elder",
        "{2}{G}",
        &["Human", "Werewolf"],
        1,
        2,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            LAMBHOLT_ELDER_SILVERPELT_WEREWOLF,
            "Silverpelt Werewolf",
            "",
            &["Werewolf"],
            4,
            5,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever this creature deals combat damage to a player, draw a card."),
        )
        .with_ability(werewolf_transform_back()),
    )
}
