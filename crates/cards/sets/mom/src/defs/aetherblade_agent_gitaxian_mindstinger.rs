use crate::helpers::*;
use crate::ids::AETHERBLADE_AGENT_GITAXIAN_MINDSTINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Aetherblade Agent: Deathtouch
// {4}{U/P}: Transform this creature. Activate only as a sorcery. ({U/P} can be paid with either {U} or 2 life.)
// // Gitaxian Mindstinger: Deathtouch
// Whenever this creature deals combat damage to a player or battle, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHERBLADE_AGENT_GITAXIAN_MINDSTINGER,
        "Aetherblade Agent",
        "{1}{B}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(transform_ability(
        "{4}{U/P}",
        "{4}{U/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            AETHERBLADE_AGENT_GITAXIAN_MINDSTINGER,
            "Gitaxian Mindstinger",
            "",
            &["Phyrexian", "Rogue"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Blue, Color::Black])
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::deals_combat_damage_to_player_or_battle(ObjectFilter::attached_self()),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
            )
            .with_text(
                "Whenever this creature deals combat damage to a player or battle, draw a card.",
            ),
        ),
    )
}
