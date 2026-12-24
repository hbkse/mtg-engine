use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Menace};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

/// A 6/6 black and red Dragon creature token with flying, menace, and
/// "Whenever this creature deals combat damage to a player, gain control of
/// target artifact that player controls."
pub fn token() -> CardDefinition {
    creature("Dragon", &[Color::Black, Color::Red], &["Dragon"], 6, 6)
        .with_keywords(&[Flying, Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact).triggering_player_controls(),
                )],
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, gain control of target artifact that player controls."),
        )
}
