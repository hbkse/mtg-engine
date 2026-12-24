use crate::helpers::{cost, token};
use crate::ids::TAINTED_ADVERSARY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;

// Tainted Adversary: Deathtouch
// When this creature enters, you may pay {2}{B} any number of times. When you pay this cost one or more times, put that many +1/+1 counters on this creature, then create twice that many 2/2 black Zombie creature tokens with decayed. (A creature with decayed can't block. When it attacks, sacrifice it at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TAINTED_ADVERSARY, "Tainted Adversary", "{1}{B}", &["Zombie"], 2, 3)
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAnyNumberOfTimes(cost("{2}{B}")),
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(Effect::seq(vec![
                        Effect::PutCounters {
                            on: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::X,
                        },
                        Effect::create_tokens_for(
                            PlayerRef::Controller,
                            token("mid", token_ids::ZOMBIE_2_2_BLACK_DECAYED),
                            Amount::Scaled(Box::new(Amount::X), 2),
                        ),
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may pay {2}{B} any number of times. When you pay this cost one or more times, put that many +1/+1 counters on this creature, then create twice that many 2/2 black Zombie creature tokens with decayed."),
    )
}
