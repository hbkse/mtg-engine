use crate::helpers::*;
use crate::ids::INVISIBLE_WOMAN_SUE_STORM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Invisible Woman, Sue Storm: Lifelink
// Whenever you put one or more +1/+1 counters on one or more other Heroes you control, you may create a 0/4 colorless Wall creature token with defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INVISIBLE_WOMAN_SUE_STORM,
        "Invisible Woman, Sue Storm",
        "{4}{W}",
        &["Human", "Hero"],
        2,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::CountersPut)
                    .by(Who::You)
                    .object(ObjectFilter::permanent().subtype("Hero").you_control().other())
                    .with(EventPredicate::Counter(CounterKind::PlusOnePlusOne)),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(token("msh", token_ids::WALL_0_4_COLORLESS_DEFENDER), 1)),
            },
        )
        .with_text("Whenever you put one or more +1/+1 counters on one or more other Heroes you control, you may create a 0/4 colorless Wall creature token with defender."),
    )
}
