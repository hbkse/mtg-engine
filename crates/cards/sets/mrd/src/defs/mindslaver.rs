use crate::helpers::*;
use crate::ids::MINDSLAVER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mindslaver: {4}, {T}, Sacrifice Mindslaver: You control target player during that player's next turn. (You see all cards that player could see and make all decisions for them.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MINDSLAVER, "Mindslaver", "{6}")
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::player()],
                Effect::control_player(0, ForAsLongAs::DuringNextTurn(PlayerRef::Target(0))),
            )
            .with_text("{4}, {T}, Sacrifice Mindslaver: You control target player during that player's next turn."),
        )
}
