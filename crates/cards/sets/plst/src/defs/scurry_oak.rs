use crate::helpers::*;
use crate::ids::SCURRY_OAK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Scurry Oak: Evolve (Whenever a creature you control enters, if that creature has greater power or toughness than this creature, put a +1/+1 counter on this creature.)
// Whenever one or more +1/+1 counters are put on this creature, you may create a 1/1 green Squirrel creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCURRY_OAK, "Scurry Oak", "{2}{G}", &["Treefolk"], 1, 2)
        .with_ability(Ability::evolve())
        .with_ability(
            Ability::triggered(
                Trigger::counters_put(
                    ObjectFilter::attached_self(),
                    CounterKind::PlusOnePlusOne,
                    Who::Any,
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::create_tokens(token("mh2", token_ids::SQUIRREL), 1)),
                },
            )
            .with_text("Whenever one or more +1/+1 counters are put on this creature, you may create a 1/1 green Squirrel creature token."),
        )
}
