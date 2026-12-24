use crate::ids::SHREDDER_SHADOW_MASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Shredder, Shadow Master: Whenever Shredder attacks a player, for each other opponent, create a token that's a copy of Shredder tapped and attacking that player, except it isn't legendary. Sacrifice those tokens at end of combat.
// Whenever Shredder deals combat damage to a player, that player loses half their life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHREDDER_SHADOW_MASTER, "Shredder, Shadow Master", "{3}{B}{B}", &["Human", "Ninja"], 5, 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                // Rule 508.3b: a player, not a planeswalker or battle.
                Trigger::On(
                    EventFilter::new(EventKind::Attacked).object(
                        ObjectFilter::attached_self()
                            .attacking_player(ControllerFilter::Opponent),
                    ),
                ),
                vec![],
                // "Each other opponent": with two players the player attacked
                // is the only one, so no tokens are made and none are
                // sacrificed.
                Effect::seq(vec![]),
            )
            .with_text("Whenever Shredder attacks a player, for each other opponent, create a token that's a copy of Shredder tapped and attacking that player, except it isn't legendary. Sacrifice those tokens at end of combat."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Triggering,
                    amount: Amount::Half {
                        of: Box::new(Amount::LifeOf(PlayerRef::Triggering)),
                        round_up: true,
                    },
                },
            )
            .with_text("Whenever Shredder deals combat damage to a player, that player loses half their life, rounded up."),
        )
}
