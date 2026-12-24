use crate::helpers::*;
use crate::ids::VIVIENS_STAMPEDE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::turn::Step;

// Vivien's Stampede: Each creature you control gains vigilance, trample, and melee until end of turn. (Whenever a creature with melee attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
// At the beginning of the next main phase this turn, draw a card for each player who was dealt combat damage this turn.
pub fn card() -> CardDefinition {
    let yours = || Objects::Matching(creatures_you_control());
    CardDefinition::sorcery(VIVIENS_STAMPEDE, "Vivien's Stampede", "{4}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_keyword(yours(), Keyword::Vigilance),
            Effect::gain_keyword(yours(), Keyword::Trample),
            Effect::gain_ability(yours(), Ability::melee()),
            Effect::Delayed {
                at: DelayedAt::NextTime(Box::new(Trigger::AnyOf(vec![
                    Trigger::step_begins(Step::PrecombatMain, Who::Any),
                    Trigger::step_begins(Step::PostcombatMain, Who::Any),
                ]))),
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::CountPlayers {
                        players: PlayerRef::EachPlayer,
                        condition: Box::new(Condition::happened_this_turn(
                            EventFilter::player_dealt_damage(Who::Any, Some(true))
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        )),
                    },
                }),
                targets: vec![],
                this_turn: true,
            },
        ]),
    )
}
