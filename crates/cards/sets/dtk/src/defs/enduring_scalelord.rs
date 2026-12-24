use crate::helpers::*;
use crate::ids::ENDURING_SCALELORD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::object::CounterKind;

// Enduring Scalelord: Flying
// Whenever one or more +1/+1 counters are put on another creature you control, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENDURING_SCALELORD, "Enduring Scalelord", "{4}{G}{W}", &["Dragon"], 4, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::counters_put(creatures_you_control().other(), CounterKind::PlusOnePlusOne, Who::Any),
            vec![],
            Effect::Optional { effect: Box::new(plus_one_counter(Objects::This)) },
        )
        .with_text("Whenever one or more +1/+1 counters are put on another creature you control, you may put a +1/+1 counter on this creature."),
    )
}
