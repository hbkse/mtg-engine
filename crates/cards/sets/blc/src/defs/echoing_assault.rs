use crate::helpers::*;
use crate::ids::ECHOING_ASSAULT;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Echoing Assault: Creature tokens you control have menace.
// Whenever you attack a player, choose target nontoken creature that's attacking that player. Create a token that's a copy of that creature, except it's 1/1. The token enters tapped and attacking that player. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ECHOING_ASSAULT, "Echoing Assault", "{4}{R}")
        .with_ability(Ability::grant(
            creatures_you_control().token(true),
            Keyword::Menace,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::AttacksPlayer {
                    attacker: Who::You,
                    defender: Who::Opponent,
                },
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .token(false)
                        .attacking_player(ControllerFilter::TriggeringPlayer),
                )],
                Effect::seq(vec![
                    Effect::CreateTokenCopies {
                        of: Objects::Target(0),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: CopyExceptions {
                            power_toughness: Some((1, 1)),
                            ..Default::default()
                        },
                        tapped: true,
 attached_to: None,
}
                    .named("created"),
                    // Rule 508.4: it enters attacking.
                    Effect::PutIntoCombatAttackingPlayer {
                        what: Objects::named("created"),
                        player: PlayerRef::Triggering,
                    },
                    at_next_end_step(Effect::sacrifice(Objects::named("created"))),
                ]),
            )
            .with_text("Whenever you attack a player, choose target nontoken creature that's attacking that player. Create a token that's a copy of that creature, except it's 1/1. The token enters tapped and attacking that player. Sacrifice it at the beginning of the next end step."),
        )
}
