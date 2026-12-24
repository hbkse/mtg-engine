use crate::ids::STRENGTH_OF_WILL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Strength of Will: Until end of turn, target creature you control gains indestructible and "Whenever this creature is dealt damage, put that many +1/+1 counters on it."
pub fn card() -> CardDefinition {
    CardDefinition::instant(STRENGTH_OF_WILL, "Strength of Will", "{1}{G}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::triggered(
                    Trigger::dealt_damage(ObjectFilter::attached_self()),
                    vec![],
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::EventAmount,
                    },
                )
                .with_text(
                    "Whenever this creature is dealt damage, put that many +1/+1 counters on it.",
                ),
            ),
        ]),
    )
}
