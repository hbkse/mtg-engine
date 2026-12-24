use crate::helpers::*;
use crate::ids::HELLKITE_TYRANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hellkite Tyrant: Flying, trample
// Whenever this creature deals combat damage to a player, gain control of all artifacts that player controls.
// At the beginning of your upkeep, if you control twenty or more artifacts, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELLKITE_TYRANT,
        "Hellkite Tyrant",
        "{4}{R}{R}",
        &["Dragon"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::GainControl {
                what: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .triggering_player_controls(),
                ),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, gain control of all artifacts that player controls."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
                20,
            ),
            vec![],
            Effect::win_the_game(),
        )
        .with_text("At the beginning of your upkeep, if you control twenty or more artifacts, you win the game."),
    )
}
