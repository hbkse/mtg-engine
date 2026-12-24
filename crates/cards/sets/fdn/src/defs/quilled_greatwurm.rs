use crate::helpers::*;
use crate::ids::QUILLED_GREATWURM;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Quilled Greatwurm: Trample. Whenever a creature you control deals combat damage during your turn, put that many +1/+1 counters on it. You may cast this card from your graveyard by removing six counters from among creatures you control in addition to paying its other costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUILLED_GREATWURM,
        "Quilled Greatwurm",
        "{4}{G}{G}",
        &["Wurm"],
        7,
        7,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::triggered_if(
        Trigger::deals_damage(creatures_you_control(), Some(true), DamageRecipient::Anything),
        Condition::YourTurn,
        vec![],
        Effect::PutCounters {
            on: Objects::Triggering,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::EventAmount,
        },
    ).with_text("Whenever a creature you control deals combat damage during your turn, put that many +1/+1 counters on it. (It must survive to get the counters.)"))
    .with_ability(Ability::CastFromGraveyardWithCosts(vec![
        Cost::remove_counters_from(ObjectFilter::creature().you_control(), None, 6),
    ]))
}
