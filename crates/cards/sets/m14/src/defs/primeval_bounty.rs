use crate::helpers::*;
use crate::ids::PRIMEVAL_BOUNTY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Primeval Bounty: Whenever you cast a creature spell, create a 3/3 green Beast creature token. Whenever you cast a noncreature spell, put three +1/+1 counters on target creature you control. Landfall — Whenever a land you control enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRIMEVAL_BOUNTY, "Primeval Bounty", "{5}{G}")
        .with_ability(Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(Creature)),
            vec![],
            Effect::create_tokens(token("fdn", token_ids::BEAST_3_3_GREEN), 1),
        ).with_text("Whenever you cast a creature spell, create a 3/3 green Beast creature token."))
        .with_ability(Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().not_type(Creature)),
            vec![TargetSpec::creature().you_control()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(3),
            },
        ).with_text("Whenever you cast a noncreature spell, put three +1/+1 counters on target creature you control."))
        .with_ability(Ability::triggered(landfall(), vec![], Effect::gain_life(3)).with_text("Landfall — Whenever a land you control enters, you gain 3 life."))
}
