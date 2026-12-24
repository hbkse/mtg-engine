use crate::ids::FURIOUS_SPINESPLITTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::object::CounterKind;

// Furious Spinesplitter: Trample
// At the beginning of your end step, put a +1/+1 counter on this creature for each opponent who was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FURIOUS_SPINESPLITTER, "Furious Spinesplitter", "{2}{R/G}{R/G}", &["Ogre", "Warrior"], 3, 3)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::CountPlayers {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(Condition::happened_this_turn(
                            EventFilter::player_dealt_damage(Who::Any, None)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        )),
                    },
                },
            )
            .with_text("At the beginning of your end step, put a +1/+1 counter on this creature for each opponent who was dealt damage this turn."),
        )
}
