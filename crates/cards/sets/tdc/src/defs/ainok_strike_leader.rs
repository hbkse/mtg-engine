use crate::helpers::*;
use crate::ids::AINOK_STRIKE_LEADER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Ainok Strike Leader: Whenever you attack with this creature and/or your commander, for each opponent, create a 1/1 red Goblin creature token that's tapped and attacking that player.
// Sacrifice this creature: Creature tokens you control gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AINOK_STRIKE_LEADER, "Ainok Strike Leader", "{1}{W}", &["Dog", "Warrior"], 2, 2)
        .with_ability(
            Ability::triggered(
                // Rule 903.3: "your commander" is the commander of your deck.
                Trigger::attack_with(
                    Who::You,
                    ObjectFilter::creature().any_of(vec![
                        ObjectFilter::attached_self(),
                        ObjectFilter::permanent()
                            .commander()
                            .owned_by(ControllerFilter::You),
                    ]),
                    1,
                ),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::seq(vec![
                        Effect::create_tokens(token("tdm", token_ids::GOBLIN_1_1_RED), 1)
                            .tokens_tapped()
                            .named("created"),
                        // Rule 508.4: attacking that player.
                        Effect::PutIntoCombatAttackingPlayer {
                            what: Objects::named("created"),
                            player: PlayerRef::ThatPlayer,
                        },
                    ])),
                },
            )
            .with_text("Whenever you attack with this creature and/or your commander, for each opponent, create a 1/1 red Goblin creature token that's tapped and attacking that player."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control().token(true)),
                    Keyword::Indestructible,
                ),
            )
            .with_text("Sacrifice this creature: Creature tokens you control gain indestructible until end of turn."),
        )
}
