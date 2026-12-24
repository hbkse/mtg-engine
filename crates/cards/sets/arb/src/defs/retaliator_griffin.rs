use crate::ids::RETALIATOR_GRIFFIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Retaliator Griffin: Flying
// Whenever a source an opponent controls deals damage to you, you may put that many +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RETALIATOR_GRIFFIN, "Retaliator Griffin", "{1}{R}{G}{W}", &["Griffin"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::in_zone(FilterZone::Any).opponent_controls(),
                    None,
                    DamageRecipient::Player(Who::You),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::EventAmount,
                    }),
                },
            )
            .with_text("Whenever a source an opponent controls deals damage to you, you may put that many +1/+1 counters on this creature."),
        )
}
