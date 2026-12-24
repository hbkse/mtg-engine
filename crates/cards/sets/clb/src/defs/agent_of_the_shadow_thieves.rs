use crate::helpers::*;
use crate::ids::AGENT_OF_THE_SHADOW_THIEVES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Agent of the Shadow Thieves: Commander creatures you own have "Whenever this creature attacks a player, if no opponent has more life than that player, put a +1/+1 counter on this creature. It gains deathtouch and indestructible until end of turn."
pub fn card() -> CardDefinition {
    // "No opponent has more life than that player": the player the creature
    // attacks is the defending player (rule 508.5).
    let an_opponent_has_more = Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                Box::new(Amount::LifeOf(PlayerRef::DefendingPlayer)),
            ),
            n: 1,
        }),
    };
    background(AGENT_OF_THE_SHADOW_THIEVES, "Agent of the Shadow Thieves", "{1}{B}").with_ability(commander_creatures_have(
    Ability::triggered_if(
        // A player, not a planeswalker or battle (rule 508.1b).
        Trigger::attacks(
            ObjectFilter::attached_self().attacking_player(ControllerFilter::Opponent),
        ),
        Condition::Not(Box::new(an_opponent_has_more)),
        vec![],
        Effect::seq(vec![
            plus_one_counter(Objects::This),
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        ]),
    )
    .with_text("Whenever this creature attacks a player, if no opponent has more life than that player, put a +1/+1 counter on this creature. It gains deathtouch and indestructible until end of turn."),
))
}
