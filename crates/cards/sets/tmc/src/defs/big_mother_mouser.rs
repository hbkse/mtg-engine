use crate::helpers::*;
use crate::ids::BIG_MOTHER_MOUSER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Big Mother Mouser: This creature enters with two +1/+1 counters on it.
// Whenever this creature attacks, double the number of +1/+1 counters on it.
// When this creature dies, create a number of 1/1 colorless Robot artifact creature tokens equal to the number of +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BIG_MOTHER_MOUSER, "Big Mother Mouser", "{4}", &["Robot"], 0, 0)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: None,
        }))
        .with_ability(
            Ability::when_attacks(Effect::DoubleCounters {
                on: Objects::This,
                counter: Some(CounterKind::PlusOnePlusOne),
            })
            .with_text("Whenever this creature attacks, double the number of +1/+1 counters on it."),
        )
        .with_ability(
            Ability::when_dies(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("tmt", token_ids::ROBOT_1_1_COLORLESS_ARTIFACT),
                // As it last existed on the battlefield (rule 603.10a).
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            ))
            .with_text("When this creature dies, create a number of 1/1 colorless Robot artifact creature tokens equal to the number of +1/+1 counters on this creature."),
        )
}
