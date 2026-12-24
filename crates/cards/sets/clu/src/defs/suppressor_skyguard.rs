use crate::helpers::*;
use crate::ids::SUPPRESSOR_SKYGUARD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageShield, DamageTo, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Suppressor Skyguard: Flying
// Whenever a player attacks you, if that player has another opponent who isn't being attacked, prevent all combat damage that would be dealt to you this combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUPPRESSOR_SKYGUARD, "Suppressor Skyguard", "{2}{W}{U}", &["Human", "Knight"], 2, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // Rule 508.3b. Only the active player attacks: "that player's
            // other opponents" are the players who are neither them nor you.
            Ability::triggered_if(
                Trigger::AttacksPlayer {
                    attacker: Who::Any,
                    defender: Who::You,
                },
                Condition::ForAnyPlayer {
                    players: PlayerRef::EachPlayer,
                    condition: Box::new(Condition::All(vec![
                        Condition::Not(Box::new(Condition::SamePlayer(
                            PlayerRef::ThatPlayer,
                            PlayerRef::Controller,
                        ))),
                        Condition::Not(Box::new(Condition::SamePlayer(
                            PlayerRef::ThatPlayer,
                            PlayerRef::ActivePlayer,
                        ))),
                        Condition::Not(Box::new(Condition::AmountAtLeast {
                            amount: count(
                                ObjectFilter::creature()
                                    .attacking_player(ControllerFilter::ThatPlayer),
                            ),
                            n: 1,
                        })),
                    ])),
                },
                vec![],
                Effect::UntilEndOfCombat(Box::new(
                    DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                        .combat()
                        .effect(),
                )),
            )
            .with_text("Whenever a player attacks you, if that player has another opponent who isn't being attacked, prevent all combat damage that would be dealt to you this combat."),
        )
}
