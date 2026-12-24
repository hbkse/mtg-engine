use crate::helpers::*;
use crate::ids::ENDLESS_FOOT_ASSAULT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Endless Foot Assault: Squad {1}{W} (As an additional cost to cast this spell, you may pay {1}{W} any number of times. When this enchantment enters, create that many tokens that are copies of it.)
// Whenever you attack, for each opponent, create a 1/1 black Ninja creature token that's tapped and attacking that player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENDLESS_FOOT_ASSAULT, "Endless Foot Assault", "{2}{W}")
        .squad("{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::seq(vec![
                        Effect::create_tokens(token("tmt", token_ids::NINJA_1_1_BLACK), 1)
                            .tokens_tapped()
                            .named("created"),
                        // Rule 508.4: attacking the player the effect names.
                        Effect::PutIntoCombatAttackingPlayer {
                            what: Objects::named("created"),
                            player: PlayerRef::ThatPlayer,
                        },
                    ])),
                },
            )
            .with_text("Whenever you attack, for each opponent, create a 1/1 black Ninja creature token that's tapped and attacking that player."),
        )
}
