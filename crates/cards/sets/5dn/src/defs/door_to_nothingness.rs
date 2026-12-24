use crate::helpers::*;
use crate::ids::DOOR_TO_NOTHINGNESS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Door to Nothingness: This artifact enters tapped.
// {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}, {T}, Sacrifice this artifact: Target player loses the game.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DOOR_TO_NOTHINGNESS, "Door to Nothingness", "{5}")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::activated(
                vec![mana("{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::player()],
                Effect::LoseGame {
                    player: PlayerRef::Target(0),
                },
            )
            .with_text("{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}, {T}, Sacrifice this artifact: Target player loses the game."),
        )
}
