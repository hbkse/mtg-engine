use crate::helpers::*;
use crate::ids::RITE_OF_ASCENSION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};

// Rite of Ascension: Battlefront — Whenever you attack, for each opponent you attacked this turn, create a tapped and attacking 2/1 red Klingon Warrior creature token with haste.
pub fn card() -> CardDefinition {
    // Rule 508.1b: an opponent a creature was declared attacking, not only
    // their planeswalkers or battles.
    let opponents_attacked = Amount::CountPlayers {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::happened_this_turn(
            EventFilter::attacked(Who::You)
                .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::ThatPlayer)),
        )),
    };
    CardDefinition::enchantment(RITE_OF_ASCENSION, "Rite of Ascension", "{2}{R}{W}").with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("trc", token_ids::KLINGON_WARRIOR),
                    opponents_attacked,
                )
                .tokens_tapped()
                .named("created"),
                Effect::PutIntoCombatAttacking(Objects::named("created")),
            ]),
        )
        .with_text("Battlefront — Whenever you attack, for each opponent you attacked this turn, create a tapped and attacking 2/1 red Klingon Warrior creature token with haste."),
    )
}
