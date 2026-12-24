use crate::helpers::*;
use crate::ids::HERD_BALOTH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Herd Baloth: Whenever one or more +1/+1 counters are put on this creature, you may create a 4/4 green Beast creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HERD_BALOTH, "Herd Baloth", "{3}{G}{G}", &["Beast"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::counters_put(
                    ObjectFilter::attached_self(),
                    CounterKind::PlusOnePlusOne,
                    Who::Any,
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::create_tokens(token("mh2", token_ids::BEAST_4_4_GREEN), 1)),
                },
            )
            .with_text("Whenever one or more +1/+1 counters are put on this creature, you may create a 4/4 green Beast creature token."),
        )
}
